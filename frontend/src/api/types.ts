// All backend contract types live here, mirroring the OpenAPI schema.
// If the backend shapes change, this (and the api/*.ts files) is all you edit.

export type Role = 'admin' | 'staff'
export type TaskStatus = 'todo' | 'in_progress' | 'done'
export type TaskPriority = 'low' | 'medium' | 'high'

export interface UserSummary {
  email: string
  role: Role
}

// ---------- Auth ----------

export interface LoginResponse {
  challenge_id: string
  email: string
  expires_in: number
  message: string
}

/** Response of POST /auth/verify-2fa */
export interface AuthResponse {
  access_token: string
  token_type: string
  expires_in: number
  user: UserSummary
}

// ---------- Tasks ----------

/** A task as returned by GET /tasks/view-my-tasks */
export interface MyTask {
  id: string
  title: string
  status: string
  priority: string
  assigned_to: string
}

/** A task as returned by POST /tasks and POST /tasks/assign */
export interface TaskWithUsers {
  id: string
  title: string
  description: string
  status: string
  priority: string
  created_by_id: string
  created_by: string
  created_at: number
  updated_at: number
  assigned_to?: string | null
  assigned_to_id?: string | null
}

export interface TaskSummary {
  total_assigned_tasks: number
}

export interface CacheMeta {
  hit: boolean
}

export interface MyTasksResponse {
  user: UserSummary
  tasks: MyTask[]
  summary: TaskSummary
  cache: CacheMeta
}

export interface CreateTaskInput {
  title: string
  description?: string
  priority?: TaskPriority | null
  status?: TaskStatus | null
}

export interface AssignTasksResponse {
  assigned: TaskWithUsers[]
}

// ---------- Development ----------

export interface EmailLog {
  id: number
  to_email: string
  subject: string
  body: string
  code: string
  created_at: number
}
