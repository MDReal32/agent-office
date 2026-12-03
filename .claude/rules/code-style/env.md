---
paths:
  - "apps/**/*.{ts,tsx}"
  - ".env.example"
---

# Environment Variable Rules

- Validate environment variables with `@t3-oss/env-core`'s `createEnv`, backed by Zod schemas, instead of hand-rolled `process.env` reads and manual checks.
- Each app defines its own env module (e.g. `src/env.ts`) exporting the `createEnv` result, and consumes that typed `env` export instead of reading `process.env` directly anywhere else in the app.
- Declare backend variables under `server`. Only add a `client` block if the app genuinely ships variables into a browser bundle.
