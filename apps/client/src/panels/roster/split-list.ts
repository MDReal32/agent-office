/**
 * The names in a comma-separated field, without blanks. A comma inside a name's brackets belongs to
 * that name, as in the tool `Bash(git add:*, git commit:*)`.
 */
export const splitList = (text: string) => {
  const names: string[] = [];
  let name = "";
  let openBrackets = 0;
  for (const letter of text) {
    if (letter === "," && openBrackets === 0) {
      names.push(name);
      name = "";
      continue;
    }
    if (letter === "(") {
      openBrackets += 1;
    }
    if (letter === ")" && openBrackets > 0) {
      openBrackets -= 1;
    }
    name += letter;
  }

  return [...names, name].map(split => split.trim()).filter(split => split !== "");
};
