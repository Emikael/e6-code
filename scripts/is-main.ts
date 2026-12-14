import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";

/**
 * Whether the module that owns `meta` is the file Node was started with, `process.argv[1]` for a script. Node versions
 * before `import.meta.main` leave it unset, and a check guarded by it alone would then do nothing and pass; so the
 * start file is compared with the module's own file instead. When that can't be done either, it throws rather than
 * guess.
 */
export function isMain(
  meta: { readonly main?: boolean; readonly url: string },
  startFile: string | undefined,
): boolean {
  if (typeof meta.main === "boolean") return meta.main;
  const self = fileURLToPath(meta.url);
  try {
    if (startFile === undefined) {
      throw new Error("Node was started with no file");
    }
    return realpathSync(startFile) === realpathSync(self);
  } catch (cause) {
    throw new Error(
      `${self}: can't tell whether this is the program Node runs`,
      { cause },
    );
  }
}
