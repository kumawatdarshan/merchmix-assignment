import { createFileRoute, redirect } from '@tanstack/react-router'
import { authStore } from '../auth/auth-store'

// Browsing to "/" sends you to the auth page (or the app if already signed in).
export const Route = createFileRoute('/')({
  beforeLoad: () => {
    throw redirect({ to: authStore.getState().token ? '/tasks' : '/login' })
  },
})
