import { useState } from 'react'
import { useRouter } from '@tanstack/react-router'
import { tasksApi } from '../api/tasks'
import type { TaskWithUsers } from '../api/types'
import { ErrorState } from './states'

const ASSIGNEE = 'jamesbond@example.com'

// There is no "list all tasks" endpoint, so the admin assigns from the
// tasks created in this session.
export function AssignPanel({ tasks }: { tasks: TaskWithUsers[] }) {
  const [selected, setSelected] = useState<Set<string>>(new Set())
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError] = useState<unknown>(null)
  const [assigned, setAssigned] = useState(false)
  const router = useRouter()

  function toggle(id: string) {
    setSelected((prev) => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  async function assignSelected() {
    setError(null)
    setAssigned(false)
    setIsSubmitting(true)
    try {
      await tasksApi.assign([...selected], ASSIGNEE)
      setSelected(new Set())
      setAssigned(true)
      // assigned tasks may now show up in "my tasks"
      await router.invalidate()
    } catch (err) {
      setError(err)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <section>
      <h2>Assign tasks to {ASSIGNEE}</h2>
      {tasks.length === 0 ? (
        <p>Create a task first; tasks created in this session appear here.</p>
      ) : (
        <>
          <ul>
            {tasks.map((t) => (
              <li key={t.id}>
                <label>
                  <input
                    type="checkbox"
                    checked={selected.has(t.id)}
                    onChange={() => toggle(t.id)}
                  />{' '}
                  {t.title} ({t.priority})
                </label>
              </li>
            ))}
          </ul>
          <button
            disabled={selected.size === 0 || isSubmitting}
            onClick={assignSelected}
          >
            {isSubmitting ? 'Assigning…' : `Assign ${selected.size} selected`}
          </button>
        </>
      )}
      {assigned && <p role="status">Tasks assigned.</p>}
      {error !== null && <ErrorState error={error} title="Could not assign tasks" />}
    </section>
  )
}
