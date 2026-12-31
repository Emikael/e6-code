// @ts-expect-error -- The page has no Node. If its types reach the page, this line fails `just types`.
export type NoNode = typeof process;
