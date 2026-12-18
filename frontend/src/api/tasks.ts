import { request } from './client'
import type {
  AssignTasksResponse,
  CreateTaskInput,
  MyTasksResponse,
  TaskWithUsers,
} from './types'

export const tasksApi = {
  myTasks: () =>
    request<MyTasksResponse>('/tasks/view-my-tasks', { auth: true }),

  // Admin only. Backend answers 403 for non-admins.
  create: (input: CreateTaskInput) =>
    request<TaskWithUsers>('/tasks', { method: 'POST', body: input, auth: true }),

  // Admin only. ASSUMPTION: body is { task_ids, assigned_to }.
  assign: (taskIds: string[], assignedTo: string) =>
    request<AssignTasksResponse>('/tasks/assign', {
      method: 'POST',
      body: { task_ids: taskIds, assigned_to: assignedTo },
      auth: true,
    }),
}
