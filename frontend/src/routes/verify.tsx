import { useState } from 'react'
import { createFileRoute, redirect, useNavigate } from '@tanstack/react-router'
import { authApi } from '../api/auth'
import type { EmailLog } from '../api/types'
import { authStore } from '../auth/auth-store'
import { ErrorState } from '../components/states'

export const Route = createFileRoute('/verify')({
  beforeLoad: () => {
    const { token, pending } = authStore.getState()
    if (token) throw redirect({ to: '/tasks' })
    if (!pending) throw redirect({ to: '/login' })
  },
  component: VerifyPage,
})

function VerifyPage() {
  const navigate = useNavigate()
  const pending = authStore.getState().pending!
  const [code, setCode] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError] = useState<unknown>(null)

  // Dev-only: show the latest emailed code so you can complete the flow locally.
  const [devLogData, setDevLogData] = useState<EmailLog | undefined>(undefined)
  const [devLogError, setDevLogError] = useState<unknown>(null)
  const [devLogPending, setDevLogPending] = useState(false)

  async function submit(e: React.FormEvent) {
    e.preventDefault()
    setError(null)
    setIsSubmitting(true)
    try {
      const res = await authApi.verify2fa({
        email: pending.email,
        code,
        challengeId: pending.challengeId,
      })
      authStore.setToken(res.access_token)
      navigate({ to: '/tasks' })
    } catch (err) {
      setError(err)
    } finally {
      setIsSubmitting(false)
    }
  }

  async function showLatestCode() {
    setDevLogError(null)
    setDevLogPending(true)
    try {
      setDevLogData(await authApi.latestEmailLog())
    } catch (err) {
      setDevLogError(err)
    } finally {
      setDevLogPending(false)
    }
  }

  return (
    <section>
      <h1>Two-factor verification</h1>
      <p>A verification code was emailed to {pending.email}.</p>
      <form onSubmit={submit}>
        <label>
          Code{' '}
          <input value={code} onChange={(e) => setCode(e.target.value)} required inputMode="numeric" />
        </label>{' '}
        <button type="submit" disabled={isSubmitting}>
          {isSubmitting ? 'Verifying…' : 'Verify'}
        </button>
      </form>
      {error !== null && <ErrorState error={error} title="Verification failed" />}

      <p>
        <button
          onClick={() => {
            authStore.logout()
            navigate({ to: '/login' })
          }}
        >
          Back to login
        </button>
      </p>

      {import.meta.env.DEV && (
        <details>
          <summary>Dev tools</summary>
          <button onClick={showLatestCode} disabled={devLogPending}>
            {devLogPending ? 'Loading…' : 'Show latest email code'}
          </button>
          {devLogError !== null && <ErrorState error={devLogError} />}
          {devLogData !== undefined && <pre>{JSON.stringify(devLogData, null, 2)}</pre>}
        </details>
      )}
    </section>
  )
}
