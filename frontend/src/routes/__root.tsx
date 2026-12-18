import { Outlet, createRootRoute, useNavigate, useRouterState } from '@tanstack/react-router'
import { authStore, useAuth } from '../auth/auth-store'
import { NotFoundState } from '../components/states'

export const Route = createRootRoute({
  component: RootLayout,
  notFoundComponent: NotFoundState,
})

function RootLayout() {
  const { token } = useAuth()
  const navigate = useNavigate()
  // True while a navigation/loader is in flight anywhere in the tree.
  const isNavigating = useRouterState({ select: (s) => s.status === 'pending' })

  function logout() {
    authStore.logout()
    navigate({ to: '/login' })
  }

  return (
    <>
      {isNavigating && (
        <div
          role="status"
          aria-label="Loading"
          style={{
            position: 'fixed',
            inset: '0 0 auto 0',
            height: 2,
            background: '#4f46e5',
          }}
        />
      )}
      <header>
        <strong>Tasks</strong> {token && <button onClick={logout}>Log out</button>}
      </header>
      <hr />
      <main>
        <Outlet />
      </main>
    </>
  )
}
