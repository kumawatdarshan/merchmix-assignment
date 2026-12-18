import { useSyncExternalStore } from 'react'

const TOKEN_KEY = 'access_token'

export interface PendingLogin {
  email: string
  challengeId?: string
}

export interface AuthState {
  token: string | null
  /** set between step 1 (password) and step 2 (2FA code) */
  pending: PendingLogin | null
}

function readToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY)
  } catch {
    return null
  }
}

let state: AuthState = { token: readToken(), pending: null }
const listeners = new Set<() => void>()

function set(next: AuthState) {
  state = next
  listeners.forEach((l) => l())
}

export const authStore = {
  getState: () => state,
  subscribe: (l: () => void) => {
    listeners.add(l)
    return () => listeners.delete(l)
  },
  setPending: (pending: PendingLogin) => set({ ...state, pending }),
  setToken: (token: string) => {
    try {
      localStorage.setItem(TOKEN_KEY, token)
    } catch {
      /* storage unavailable: token stays in memory only */
    }
    set({ token, pending: null })
  },
  logout: () => {
    try {
      localStorage.removeItem(TOKEN_KEY)
    } catch {
      /* ignore */
    }
    set({ token: null, pending: null })
  },
}

export function useAuth(): AuthState {
  return useSyncExternalStore(authStore.subscribe, authStore.getState)
}
