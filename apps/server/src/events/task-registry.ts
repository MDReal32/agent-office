/**
 * Remembers which occupant runs each task, by the task's id and by the id of the Agent tool call that
 * started it, since the SDK names a subagent's messages by that call and its progress by the task.
 */
export class TaskRegistry {
  private readonly occupantByTask = new Map<string, string>();
  private readonly occupantByToolUse = new Map<string, string>();

  register(taskId: string, toolUseId: string | undefined, occupantId: string) {
    this.occupantByTask.set(taskId, occupantId);
    if (toolUseId) {
      this.occupantByToolUse.set(toolUseId, occupantId);
    }
  }

  occupantOfTask(taskId: string) {
    return this.occupantByTask.get(taskId) ?? null;
  }

  occupantOfToolUse(toolUseId: string) {
    return this.occupantByToolUse.get(toolUseId) ?? null;
  }
}
