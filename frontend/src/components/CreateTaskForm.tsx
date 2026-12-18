import { useState } from 'react'
import { tasksApi } from '../api/tasks'
import type { CreateTaskInput, TaskPriority, TaskStatus, TaskWithUsers } from '../api/types'
import { ErrorState } from './states'

export function CreateTaskForm({ onCreated }: { onCreated: (t: TaskWithUsers) => void }) {
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [status, setStatus] = useState<TaskStatus>('todo')
  const [priority, setPriority] = useState<TaskPriority>('medium')
  const [isSubmitting, setIsSubmitting] = useState(false)
  const [error, setError] = useState<unknown>(null)
  const [created, setCreated] = useState(false)

  async function submit(e: React.FormEvent) {
    e.preventDefault()
    setError(null)
    setCreated(false)
    setIsSubmitting(true)
    try {
      const input: CreateTaskInput = { title, description, status, priority }
      const task = await tasksApi.create(input)
      onCreated(task)
      setCreated(true)
      setTitle('')
      setDescription('')
    } catch (err) {
      setError(err)
    } finally {
      setIsSubmitting(false)
    }
  }

  return (
    <section>
      <h2>Create task</h2>
      <form onSubmit={submit}>
        <div>
          <label>
            Title{' '}
            <input value={title} onChange={(e) => setTitle(e.target.value)} required />
          </label>
        </div>
        <div>
          <label>
            Description{' '}
            <input value={description} onChange={(e) => setDescription(e.target.value)} />
          </label>
        </div>
        <div>
          <label>
            Status{' '}
            <select value={status} onChange={(e) => setStatus(e.target.value as TaskStatus)}>
              <option value="todo">todo</option>
              <option value="in_progress">in_progress</option>
              <option value="done">done</option>
            </select>
          </label>{' '}
          <label>
            Priority{' '}
            <select value={priority} onChange={(e) => setPriority(e.target.value as TaskPriority)}>
              <option value="low">low</option>
              <option value="medium">medium</option>
              <option value="high">high</option>
            </select>
          </label>
        </div>
        <button type="submit" disabled={isSubmitting}>
          {isSubmitting ? 'Creating…' : 'Create task'}
        </button>
      </form>

      {created && <p role="status">Task created.</p>}
      {error !== null && <ErrorState error={error} title="Could not create task" />}
    </section>
  )
}
