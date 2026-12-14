/** The signals that stop a helper script as Ctrl-C does. */
export const stopSignals = [
  "SIGINT",
  "SIGTERM",
  "SIGHUP",
  "SIGQUIT",
  "SIGALRM",
] as const;

/** On each of the stop signals, runs `stop`, then exits with 130. */
export function onStopSignal(stop: () => void) {
  for (const signal of stopSignals) {
    process.on(signal, () => {
      stop();
      process.exit(130);
    });
  }
}
