import { type FormEvent, useState } from "react";

import { describeError } from "../connection/describe-error";
import { signInWithPassword } from "./sign-in-with-password";
import { startGithubSignIn } from "./start-github-sign-in";
import type { StoredSession } from "./types/stored-session";

interface SignInFormProps {
  notice: string | null;
  onSignedIn: (session: StoredSession) => void;
}

export const SignInForm = ({ notice, onSignedIn }: SignInFormProps) => {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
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

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setSigningIn(true);
    setFailure(null);
    try {
      onSignedIn(await signInWithPassword({ email: email.trim(), password }));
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
          Sign in with GitHub
        </button>
        <form onSubmit={submit} className="flex flex-col gap-3 border-t border-slate-800 pt-4">
          <h2 className="text-sm font-medium text-slate-400">Root account</h2>
          <input
            type="email"
            autoComplete="username"
            required
            value={email}
            onChange={event => setEmail(event.target.value)}
            placeholder="Email"
            className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm outline-none focus:border-sky-500"
          />
          <input
            type="password"
            autoComplete="current-password"
            required
            value={password}
            onChange={event => setPassword(event.target.value)}
            placeholder="Password"
            className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm outline-none focus:border-sky-500"
          />
          <button
            type="submit"
            disabled={signingIn || !email.trim() || !password}
            className="rounded-lg border border-slate-700 px-3 py-1.5 text-sm hover:bg-slate-800 disabled:opacity-50"
          >
            {signingIn ? "Signing in…" : "Sign in"}
          </button>
        </form>
      </div>
    </main>
  );
};
