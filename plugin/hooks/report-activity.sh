# Reports a Claude Code event to the office that is open in the session's workspace. It runs for every
# tool call, so it starts no program unless an office is open. The office writes its address, its
# executable and the key its reports need into its workspace's run folder while it is.

find_open_office() {
  directory=$1
  until [ -f "$directory/.claude/office/run/hook" ]; do
    if [ -e "$directory/.git" ] || [ "$directory" = "${directory%/*}" ]; then
      return 1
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

{
  read -r office_url
  read -r executable
  read -r AGENT_OFFICE_HOOK_KEY
} <"$directory/.claude/office/run/hook"

if [ -x "$executable" ]; then
  export AGENT_OFFICE_HOOK_KEY
  exec "$executable" hook "$office_url"
fi
