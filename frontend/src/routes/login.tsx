import { useState } from 'react'
import { createFileRoute, redirect, useNavigate } from '@tanstack/react-router'
import { authApi } from '../api/auth'
import { authStore } from '../auth/auth-store'
import { ErrorState } from '../components/states'

export const Route = createFileRoute('/login')({
  beforeLoad: () => {
    if (authStore.getState().token) throw redirect({ to: '/tasks' })
  },
  component: LoginPage,
})

function LoginPage() {
  const navigate = useNavigate()
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError] = useState<unknown>(null)

  async function submit(e: React.FormEvent) {
    e.preventDefault()
    setError(null)
    setIsSubmitting(true)
    try {
      const res = await authApi.login(email, password)
      authStore.setPending({ email, challengeId: res.challenge_id })
      navigate({ to: '/verify' })
    } catch (err) {
      setError(err)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <section>
      <h1>Log in</h1>
      <form onSubmit={submit}>
        <div>
          <label>
            Email{' '}
            <input type="email" value={email} onChange={(e) => setEmail(e.target.value)} required />
          </label>
        </div>
        <div>
          <label>
            Password{' '}
            <input type="password" value={password} onChange={(e) => setPassword(e.target.value)} required />
          </label>
        </div>
        <button type="submit" disabled={isSubmitting}>
          {isSubmitting ? 'Signing in…' : 'Continue'}
        </button>
      </form>
      {error !== null && <ErrorState error={error} title="Login failed" />}
    </section>
  )
}
