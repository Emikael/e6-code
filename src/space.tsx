import { type KeyboardEvent, useId, useLayoutEffect, useRef } from "react";

import { focusWithRing } from "./focus-ring.ts";
import { folderStateOf } from "./folder-state.ts";
import { letterOf } from "./letter.ts";
import { type Place, PLACES } from "./places.ts";
import type { Listed } from "./repositories.ts";

/**
 * Splits a folder's path before its last folder, so that the header can shorten it in the middle (§1 rule 5): the
 * start gives way first, ending in "…", and the folder's name stays.
 */
function splitPath(path: string): [string, string] {
  const last = path.lastIndexOf("/");
  return last > 0 ? [path.slice(0, last), path.slice(last)] : ["", path];
}

/**
 * The open repository's space (BD-004), in the content column: the header with the repository's glyph, its name, its
 * folder's path under the name, and a tab for each of its five places; then the place that shows, which says that it
 * comes in a later build. The tabs are one Tab stop: ← and → move along them, and a place shows as its tab takes
 * focus. When the place changes another way, as ⌘1 to ⌘5 or another repository opening change it, focus on a tab
 * moves to the selected one. The place takes focus next, so focus goes from the header to the content. Keys with ⌘,
 * ⌃ or ⌥ held are left to macOS.
 *
 * While the repository's folder is missing, or macOS refuses it, the header still shows its path, and each place says
 * so in the words and with the icon of its dock item, in place of its placeholder (BD-004 built beside BD-006).
 *
 * BD-007: the header's second line shows the repository's remote when it has one, as the core reduced it, and its
 * folder's path when it has none or the folder is away. Either is shortened in the middle, and is whole in its tooltip.
 */
export function Space({
  repository,
  place,
  onChoose,
}: {
  repository: Listed;
  place: Place;
  /** Called as the user chooses a place with a tab. */
  onChoose: (place: Place) => void;
}) {
  const ids = useId();
  const tabId = (id: Place) => `${ids}-${id}`;
  const panelId = `${ids}-place`;
  const tabList = useRef<HTMLDivElement>(null);
  const at = Math.max(
    PLACES.findIndex((each) => each.id === place),
    0,
  );
  const folder = folderStateOf(repository);
  // The core sends no remote while the folder is away.
  const second = repository.remote ?? repository.path;
  const [head, tail] = splitPath(second);

  // Focus on a tab that is no longer the Tab stop moves to the one that is, before the change is drawn. Only the menu
  // and the core change the place under a focused tab, so that tab shows the focus ring (focus-ring.ts).
  useLayoutEffect(() => {
    const focused = document.activeElement;
    if (
      focused instanceof HTMLElement &&
      focused.tabIndex !== 0 &&
      tabList.current?.contains(focused)
    ) {
      focusWithRing(
        tabList.current.querySelector<HTMLElement>('[tabindex="0"]'),
      );
    }
  });

  function moveOnArrow(event: KeyboardEvent) {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const step =
      event.key === "ArrowLeft" ? -1 : event.key === "ArrowRight" ? 1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const to = Math.min(Math.max(at + step, 0), PLACES.length - 1);
    const next = PLACES[to];
    if (!next) return;
    onChoose(next.id);
    tabList.current
      ?.querySelectorAll<HTMLElement>('[role="tab"]')
      .item(to)
      .focus();
  }

  return (
    <div className="space">
      <header className="space-header">
        <span
          className="glyph space-glyph"
          data-colour={repository.colour}
          aria-hidden="true"
        >
          {letterOf(repository.name)}
        </span>
        <div className="space-title">
          <h1 className="space-name">{repository.name}</h1>
          <p className="space-path" title={second}>
            <span className="space-path-head">{head}</span>
            <span className="space-path-tail">{tail}</span>
          </p>
        </div>
        <div
          className="place-tabs"
          role="tablist"
          aria-label="Places"
          ref={tabList}
          onKeyDown={moveOnArrow}
        >
          {PLACES.map(({ id, name }) => (
            <button
              key={id}
              type="button"
              className="place-tab"
              role="tab"
              id={tabId(id)}
              aria-selected={id === place}
              aria-controls={id === place ? panelId : undefined}
              tabIndex={id === place ? 0 : -1}
              onClick={() => onChoose(id)}
            >
              {name}
            </button>
          ))}
        </div>
      </header>
      <div
        className="place"
        role="tabpanel"
        id={panelId}
        aria-labelledby={tabId(PLACES[at]?.id ?? place)}
        tabIndex={0}
      >
        {folder ? (
          <p className="place-placeholder place-folder">
            <folder.Icon aria-hidden="true" size={16} />
            {folder.words}
          </p>
        ) : (
          <p className="place-placeholder">
            {PLACES[at]?.name} will be here in a later build.
          </p>
        )}
      </div>
    </div>
  );
}
