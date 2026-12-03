const ACCEPTED_CLIENT_ID = "Iv1.right";

const ACCEPTED_SECRET = "right-secret";

/**
 * Stands in for GitHub's token endpoint: it accepts `Iv1.right` with `right-secret`, refusing only the
 * made-up code, and refuses any other pair.
 */
export const answerGithubCheck = async (_url: URL | RequestInfo, init?: RequestInit) => {
  const { client_id: clientId, client_secret: clientSecret } = JSON.parse(String(init?.body));
  const error =
    clientId === ACCEPTED_CLIENT_ID && clientSecret === ACCEPTED_SECRET
      ? "bad_verification_code"
      : "incorrect_client_credentials";

  return Response.json({ error });
};
