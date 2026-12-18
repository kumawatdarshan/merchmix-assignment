import type { ErrorComponentProps } from '@tanstack/react-router'
import { Link, useRouter } from '@tanstack/react-router'
import { describeApiError } from '../api/client'

/** Inline loading indicator (route pending, background refetch, …). */
export function LoadingState({ label = 'Loading…' }: { label?: string }) {
  return (
    <p role="status" aria-live="polite">
      {label}
    </p>
  )
}

/** Inline error with an optional retry action. */
export function ErrorState({
  error,
  title = 'Something went wrong',
  onRetry,
}: {
  error: unknown
  title?: string
  onRetry?: () => void
}) {
  return (
    <div role="alert">
      <p>
        <strong>{title}</strong>
      </p>
      <p>{describeApiError(error)}</p>
      {onRetry && (
        <button type="button" onClick={onRetry}>
          Retry
        </button>
      )}
    </div>
  )
}

export function NotFoundState() {
  return (
    <p>
      Page not found. <Link to="/">Go home</Link>
    </p>
  )
}

/** Default pending component for routes without their own. */
export function RoutePending() {
  return <LoadingState />
}

/** Default error component: shows the failure and retries the route loaders. */
export function RouteError({ error, reset }: ErrorComponentProps) {
  const router = useRouter()
  return (
    <ErrorState
      error={error}
      onRetry={() => {
        reset()
        router.invalidate()
      }}
    />
  )
}
