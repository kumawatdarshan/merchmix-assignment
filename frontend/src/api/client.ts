import { authStore } from "../auth/auth-store";

export const API_URL: string =
	import.meta.env.VITE_API_URL ?? (import.meta.env.DEV ? "/api" : "http://localhost:3000");

export class ApiError extends Error {
	status: number;
	body: unknown;
	constructor(status: number, message: string, body: unknown) {
		super(message);
		this.name = "ApiError";
		this.status = status;
		this.body = body;
	}
}

/** Human-friendly message for anything thrown by the API layer. */
export function describeApiError(error: unknown): string {
	if (error instanceof ApiError) {
		switch (error.status) {
			case 0:
				return error.message;
			case 403:
				return "Permission denied: you are not allowed to do that.";
			case 404:
				return "The requested resource was not found.";
			case 500:
			case 502:
			case 503:
			case 504:
				return "The server is unavailable right now. Please try again.";
			default:
				return error.message;
		}
	}
	if (error instanceof Error) return error.message;
	return "An unexpected error occurred.";
}

function extractMessage(body: unknown, fallback: string): string {
	if (body && typeof body === "object") {
		const b = body as Record<string, unknown>;
		const m = b.detail ?? b.message ?? b.error;
		if (typeof m === "string") return m;
		if (m) return JSON.stringify(m);
	}
	return fallback;
}

interface RequestOptions {
	method?: "GET" | "POST";
	body?: unknown;
	/** attach the JWT (protected endpoints) */
	auth?: boolean;
}

export async function request<T>(
	path: string,
	{ method = "GET", body, auth = false }: RequestOptions = {},
): Promise<T> {
	const headers: Record<string, string> = {};
	if (body !== undefined) headers["Content-Type"] = "application/json";
	if (auth) {
		const token = authStore.getState().token;
		if (token) headers.Authorization = `Bearer ${token}`;
	}

	let res: Response;
	try {
		res = await fetch(`${API_URL}${path}`, {
			method,
			headers,
			body: body !== undefined ? JSON.stringify(body) : undefined,
		});
	} catch {
		throw new ApiError(0, "Network error: could not reach the server.", null);
	}

	const text = await res.text();
	let parsed: unknown = null;
	if (text) {
		try {
			parsed = JSON.parse(text);
		} catch {
			parsed = text;
		}
	}

	if (!res.ok) {
		// expired / invalid token on a protected call -> drop the session
		if (res.status === 401 && auth) authStore.logout();
		throw new ApiError(
			res.status,
			extractMessage(parsed, `Request failed (${res.status})`),
			parsed,
		);
	}
	return parsed as T;
}
