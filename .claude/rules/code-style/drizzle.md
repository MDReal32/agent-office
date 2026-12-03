---
paths:
  - "**/database/**/*.ts"
  - "**/drizzle.config.ts"
  - "**/drizzle/**/*"
---

# Drizzle Rules

- A Drizzle table file owns one persistence entity.
- The table and its directly inferred `$inferSelect` / `$inferInsert` types stay in the same file; treat them as one persistence entity.
- Do not create separate files only for directly inferred select/insert aliases.
- Separate enum definitions, relation definitions, or reusable column builders only when they have their own meaningful responsibility.
- In a NestJS app, a table file lives inside the module that owns that entity (see [nestjs.md](nestjs.md) > Structure), not in a shared cross-module schema directory.
