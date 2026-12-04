import { createZodDto } from "nestjs-zod";

import { githubTokenSchema } from "../schema/github-token.schema";

export class GithubTokenDto extends createZodDto(githubTokenSchema) {}
