import { type MediaAnswer, REDUCED_MOTION } from "./theme/appearance.ts";

/** Runs a switch of space: `update` draws the new space. */
export type SpaceCrossfade = (update: () => void) => void;

/** The part of the web view's view transition a switch of space needs. */
type StartTransition = (update: () => void) => {
  readonly finished: Promise<unknown>;
};

interface SpaceCrossfadeParts {
  /** The page's root, which carries `data-crossfade="space"` while a switch runs. */
  readonly root: HTMLElement;
  readonly media: (query: string) => MediaAnswer;
  /** The web view's view transition, or undefined where it has none. */
  readonly start: StartTransition | undefined;
}

/**
 * BD-004 "Motion": a switch of space crossfades through the view transition, with the root marked from before the old
 * look is taken until the transition ends, so the style sheet fades the content column on its own (decision 0007).
 * With Reduce Motion on at that moment, or no view transitions, it is instant, as the theme's crossfade is
 * (decision 0003). A switch that starts before the last one ends keeps the mark until it ends itself.
 */
export function crossfadeSpaces({
  root,
  media,
  start,
}: SpaceCrossfadeParts): SpaceCrossfade {
  const reducedMotion = media(REDUCED_MOTION);
  let running: object | undefined;
  return (update) => {
    if (start === undefined || reducedMotion.matches) {
      update();
      return;
    }
    root.dataset.crossfade = "space";
    const transition = start(update);
    running = transition;
    const ended = () => {
      if (running !== transition) return;
      running = undefined;
      delete root.dataset.crossfade;
    };
    void transition.finished.then(ended, ended);
  };
}
