import { HR_COMMAND_PROGRAMS, HR_EXACT_COMMANDS, SHELL_FORBIDDEN_TEXT, SHELL_SEGMENT_SEPARATOR } from "../const";
import { stripHeredocBodies } from "./strip-heredoc-bodies";

/**
 * Whether a shell command is only git and `gh` calls and the docs check chained with `&&`, `||`, `;`, `|` or new
 * lines: no command substitution, no redirection and no background job. A heredoc's body is not
 * read, since it is text fed to the command and never run.
 */
export const isHrCommandAllowed = (command: string) => {
  const text = stripHeredocBodies(command);
  const chained = text.replaceAll("&&", "\n");
  if (SHELL_FORBIDDEN_TEXT.some(forbidden => chained.includes(forbidden))) {
    return false;
  }

  return text
    .split(SHELL_SEGMENT_SEPARATOR)
    .map(segment => segment.trim())
    .filter(segment => segment !== "")
    .every(
      segment =>
        HR_EXACT_COMMANDS.includes(segment) ||
        HR_COMMAND_PROGRAMS.some(program => segment === program || segment.startsWith(`${program} `))
    );
};
