import { z } from "zod";

import { isBareHost } from "../utils/is-bare-host";

export const githubHostSchema = z.string().trim().toLowerCase().refine(isBareHost, {
  message: "give the host alone, such as github.com or github.example.com, without https:// or a path"
});
