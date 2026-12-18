import { getRouteApi, useMatch, useRouter } from '@tanstack/react-router'

const routeApi = getRouteApi('/tasks')

export function TaskList() {
  const { user, tasks, summary, cache } = routeApi.useLoaderData()
  const router = useRouter()
  const isFetching = useMatch({
    from: '/tasks',
    select: (match) => match.isFetching !== false,
  })

  return (
    <section>
      <h2>My tasks</h2>
      <p>
        Signed in as {user.email} ({user.role}) · {summary.total_assigned_tasks}{' '}
        assigned · cache {cache.hit ? 'hit' : 'miss'}{' '}
        <button onClick={() => router.invalidate()} disabled={isFetching}>
          {isFetching ? 'Refreshing…' : 'Refresh'}
        </button>
      </p>

      {tasks.length === 0 ? (
        <p>No tasks assigned to you yet.</p>
      ) : (
        <ul>
          {tasks.map((t) => (
            <li key={t.id}>
              <strong>{t.title}</strong> — status: {t.status}, priority:{' '}
              {t.priority}
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
