# Reports a Claude Code event to the office that is open in the session's workspace. It runs for every
# tool call, so it starts no program unless an office is open. While it is, the office writes a name
# into the run folder of its workspace, or of the office home that has the workspace in repos/, and its
# address, its executable and the key its reports need into the file of that name in the person's home.
# The program to run is never taken from the workspace, whose files a repository may bring.

has_open_office() {
  for run_directory in "$1/.claude/office/run" "$1/.state/run"; do
    if [ -f "$run_directory/hook" ]; then
      return 0
    fi
  done
  return 1
}

find_open_office() {
  directory=$1
  until has_open_office "$directory"; do
    if [ -e "$directory/.git" ] || [ "$directory" = "${directory%/*}" ]; then
      repositories=${directory%/*}
      [ "${repositories##*/}" = repos ] && has_open_office "${repositories%/*}"
      return
    fi
    directory=${directory%/*}
  done
}

find_main_checkout() {
  [ -f "$1/.git" ] || return 1
  read -r _ git_directory <"$1/.git"
  case $git_directory in
    /* | ?:*) ;;
    *) git_directory=$1/$git_directory ;;
  esac
  main_checkout=${git_directory%/.git/worktrees/*}
  [ "$main_checkout" != "$git_directory" ]
}

if [ -n "$AGENT_OFFICE_SESSION" ] || [ -z "$CLAUDE_PROJECT_DIR" ]; then
  exit 0
fi

if ! find_open_office "$CLAUDE_PROJECT_DIR"; then
  worktree=$directory
  find_main_checkout "$worktree" || exit 0
  find_open_office "$main_checkout${CLAUDE_PROJECT_DIR#"$worktree"}" || exit 0
fi

read -r office_name <"$run_directory/hook"
case $office_name in
  '' | *[!A-Za-z0-9_-]*) exit 0 ;;
esac
office=$HOME/.agent-office/offices/$office_name
[ -f "$office" ] || exit 0

{
  read -r office_url
  read -r executable
  read -r AGENT_OFFICE_HOOK_KEY
} <"$office"

if [ -x "$executable" ]; then
  export AGENT_OFFICE_HOOK_KEY
  exec "$executable" hook "$office_url"
fi
