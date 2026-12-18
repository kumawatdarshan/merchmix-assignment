import { request } from './client'
import type { AuthResponse, EmailLog, LoginResponse } from './types'

export const authApi = {
  login: (email: string, password: string) =>
    request<LoginResponse>('/auth/login', {
      method: 'POST',
      body: { email, password },
    }),

  verify2fa: (input: { email: string; code: string; challengeId?: string }) =>
    request<AuthResponse>('/auth/verify-2fa', {
      method: 'POST',
      body: {
        email: input.email,
        code: input.code,
        ...(input.challengeId ? { challenge_id: input.challengeId } : {}),
      },
    }),

  /** Development-only helper: latest verification email. */
  latestEmailLog: () => request<EmailLog>('/dev/email-logs/latest'),
}
