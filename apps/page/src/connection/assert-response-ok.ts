export const assertResponseOk = (response: Response) => {
  if (!response.ok) {
    throw new Error(`The office answered ${response.status} ${response.statusText} for ${response.url}.`);
  }
};
