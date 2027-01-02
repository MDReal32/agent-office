import { useState } from "react";

import { describeError } from "../connection/describe-error";
import { startGithubSignIn } from "./start-github-sign-in";

interface SignInFormProps {
  notice: string | null;
}

export const SignInForm = ({ notice }: SignInFormProps) => {
  const [signingIn, setSigningIn] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);

  const signInWithGithub = async () => {
    setSigningIn(true);
    setFailure(null);
    try {
      await startGithubSignIn();
    } catch (error) {
      setFailure(describeError(error));
      setSigningIn(false);
    }
  };

  return (
    <main className="flex h-full items-center justify-center p-4">
      <div className="flex w-full max-w-md flex-col gap-4 rounded-xl bg-slate-900 p-6 shadow-xl">
        <h1 className="text-xl font-semibold">Agent office</h1>
        <p className="text-sm text-slate-400">
          Sign in with your GitHub account. You need to be in the GitHub organization the office lets in.
        </p>
        {(failure ?? notice) && <p className="text-sm text-red-400">{failure ?? notice}</p>}
        <button
          type="button"
          onClick={signInWithGithub}
          disabled={signingIn}
          className="rounded-lg bg-sky-600 px-3 py-2 font-medium hover:bg-sky-500 disabled:opacity-50"
        >
          {signingIn ? "Signing in…" : "Sign in with GitHub"}
        </button>
      </div>
    </main>
  );
};
