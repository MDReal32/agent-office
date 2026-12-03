---
paths:
  - "**/*.schema.ts"
  - "**/schema/**/*.ts"
  - "**/dto/**/*.ts"
  - "**/env.ts"
---

# Zod Rules

- A `*.schema.ts` file may keep a schema together with its directly inferred `z.infer` type and meaningful derived variants from that schema.
- Schema files must not contain unrelated functions, classes, enums, constants, or trivial duplicate aliases.
- This is an explicit exception to one-file-one-entity because the schema and its inferred type represent the same contract.
- In a NestJS app, a domain schema lives in its own `schema/` folder inside the module that owns that domain concept (see [nestjs.md](nestjs.md) > Structure), not alongside `dto/` and not in a shared cross-module schema directory. Environment variable validation is the one exception — see [env.md](env.md).
