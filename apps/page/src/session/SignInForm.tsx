import { type FormEvent, useState } from "react";

import { describeError } from "../connection/describe-error";
import { postAdminAuth } from "./post-admin-auth";
import type { AdminSession } from "./types/admin-session";

interface SignInFormProps {
  notice: string | null;
  onSignedIn: (session: AdminSession) => void;
}

export const SignInForm = ({ notice, onSignedIn }: SignInFormProps) => {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [signingIn, setSigningIn] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setSigningIn(true);
    setFailure(null);
    try {
      const session = await postAdminAuth({ route: "token", body: { email: email.trim(), password } });
      if (session) {
        onSignedIn(session);
        return;
      }
      setFailure("The email or password is incorrect.");
    } catch (error) {
      setFailure(describeError(error));
    } finally {
      setSigningIn(false);
    }
  };

  return (
    <main className="flex h-full items-center justify-center p-4">
      <form onSubmit={submit} className="flex w-full max-w-md flex-col gap-4 rounded-xl bg-slate-900 p-6 shadow-xl">
        <h1 className="text-xl font-semibold">Agent office</h1>
        <p className="text-sm text-slate-400">
          Sign in with your admin panel account. Your roles need the office.use permission.
        </p>
        <input
          type="email"
          autoComplete="username"
          required
          value={email}
          onChange={event => setEmail(event.target.value)}
          placeholder="Email"
          className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 outline-none focus:border-sky-500"
        />
        <input
          type="password"
          autoComplete="current-password"
          required
          value={password}
          onChange={event => setPassword(event.target.value)}
          placeholder="Password"
          className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 outline-none focus:border-sky-500"
        />
        {(failure ?? notice) && <p className="text-sm text-red-400">{failure ?? notice}</p>}
        <button
          type="submit"
          disabled={signingIn || !email.trim() || !password}
          className="rounded-lg bg-sky-600 px-3 py-2 font-medium hover:bg-sky-500 disabled:opacity-50"
        >
          {signingIn ? "Signing in…" : "Sign in"}
        </button>
      </form>
    </main>
  );
};
