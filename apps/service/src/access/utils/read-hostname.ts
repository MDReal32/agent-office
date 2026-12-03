export const readHostname = (hostHeader: string | undefined) => {
  if (!hostHeader || !URL.canParse(`http://${hostHeader}`)) {
    return null;
  }

  return new URL(`http://${hostHeader}`).hostname;
};
