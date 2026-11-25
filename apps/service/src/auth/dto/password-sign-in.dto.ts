import { createZodDto } from "nestjs-zod";

import { passwordSignInSchema } from "../schema/password-sign-in.schema";

export class PasswordSignInDto extends createZodDto(passwordSignInSchema) {}
