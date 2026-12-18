import { useEffect, useState } from 'react'
import type { ErrorComponentProps } from '@tanstack/react-router'
import { createFileRoute, redirect, useNavigate, useRouter } from '@tanstack/react-router'
import { ApiError } from '../api/client'
import { tasksApi } from '../api/tasks'
import type { TaskWithUsers } from '../api/types'
import { authStore, useAuth } from '../auth/auth-store'
import { AssignPanel } from '../components/AssignPanel'
import { CreateTaskForm } from '../components/CreateTaskForm'
import { ErrorState, LoadingState } from '../components/states'
import { TaskList } from '../components/TaskList'

export const Route = createFileRoute('/tasks')({
  // protected route: must have a token
  beforeLoad: () => {
    if (!authStore.getState().token) throw redirect({ to: '/login' })
  },
  loader: async () => {
    try {
      return await tasksApi.myTasks()
    } catch (error) {
      // expired/invalid token: the api client has already cleared the session
      if (error instanceof ApiError && error.status === 401) {
        throw redirect({ to: '/login' })
      }
      throw error
    }
  },
  pendingComponent: TasksPending,
  errorComponent: TasksError,
  component: TasksPage,
})

function TasksPending() {
  return <LoadingState label="Loading tasks…" />
}

function TasksError({ error, reset }: ErrorComponentProps) {
  const router = useRouter()
  return (
    <ErrorState
      error={error}
      title="Could not load tasks"
      onRetry={() => {
        reset()
        router.invalidate()
      }}
    />
  )
}

function TasksPage() {
  const { token } = useAuth()
  const navigate = useNavigate()
  const [created, setCreated] = useState<TaskWithUsers[]>([])

  // token cleared mid-session (logout, or API returned 401) -> back to auth
  useEffect(() => {
    if (!token) navigate({ to: '/login' })
  }, [token, navigate])

  if (!token) return null

  return (
    <>
      <TaskList />
      <hr />
      <CreateTaskForm onCreated={(t) => setCreated((prev) => [t, ...prev])} />
      <hr />
      <AssignPanel tasks={created} />
    </>
  )
}
