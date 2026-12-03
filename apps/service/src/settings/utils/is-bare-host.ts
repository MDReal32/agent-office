/**
 * Whether `value` is a host name, with an optional port, and nothing else: no scheme, path, query or
 * credentials.
 */
export const isBareHost = (value: string) => {
  if (!URL.canParse(`https://${value}`)) {
    return false;
  }

  return new URL(`https://${value}`).host === value;
};
