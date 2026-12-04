export class SetupUnfinishedError extends Error {
  constructor(workspaceRoot: string) {
    super(
      `the office isn't set up in ${workspaceRoot} yet: nobody could sign in to it. Run \`agent-office setup\` there first.`
    );
    this.name = "SetupUnfinishedError";
  }
}
