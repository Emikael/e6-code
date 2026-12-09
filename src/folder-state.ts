// Each icon's own entry, as in first-run.tsx.
import { FolderDashedIcon } from "@phosphor-icons/react/FolderDashed";
import { FolderLockIcon } from "@phosphor-icons/react/FolderLock";

import type { Listed, Presence } from "./repositories.ts";

/**
 * What a repository whose folder is gone or refused says, and its icon (BD-006, decision 0006): under its dock item's
 * name, and in each place of its space (BD-004 built beside BD-006, decision 0007).
 */
const FOLDER_STATES: Record<
  Exclude<Presence, "found">,
  { words: string; Icon: typeof FolderDashedIcon }
> = {
  missing: { words: "Folder not found", Icon: FolderDashedIcon },
  refused: { words: "macOS denied access", Icon: FolderLockIcon },
};

/** What `repository`'s folder says, or nothing while it is there. */
export const folderStateOf = (repository: Listed) =>
  repository.folder === "found" ? null : FOLDER_STATES[repository.folder];
