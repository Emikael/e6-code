// What the page must not do (RNF-SEG-02), as data. Every script is a function body.

// Only Tauri's own refusal counts: a command that does not exist must not look refused.
const invoke = (command: string, args: Record<string, unknown> = {}) =>
  `return __TAURI_INTERNALS__.invoke("${command}", ${JSON.stringify(args)}).then(
     () => "accepted",
     (error) => String(error).includes("not allowed") ? "refused" : String(error))`;

const webRtcIn = (scope: string) =>
  `typeof ${scope}.RTCPeerConnection + " " + typeof ${scope}.webkitRTCPeerConnection`;

const webRtcInFrame = (setup: string) =>
  `const frame = document.createElement("iframe"); ${setup}
   document.body.append(frame);
   const found = ${webRtcIn("frame.contentWindow")};
   frame.remove();
   return found`;

/**
 * Scripts and what each one gives in a page that is closed as it should be.
 *
 * Not here, because nothing could make them fail: a new window, which never opens in the
 * test build, where the WebDriver server takes the place of the window's UI delegate; a
 * `file:` address, which WebKit refuses whatever the app's settings; and a prefetch, which
 * this web view never sends.
 */
export const inPage = [
  {
    name: "the app's version is refused",
    script: invoke("plugin:app|version"),
    gives: "refused",
  },
  {
    name: "changing the title is refused",
    script: invoke("plugin:window|set_title", { value: "x" }),
    gives: "refused",
  },
  {
    name: "listening to events is refused",
    script: invoke("plugin:event|listen", {
      event: "a",
      target: { kind: "Any" },
      handler: 1,
    }),
    gives: "refused",
  },
  {
    name: "control: moving the window is accepted",
    script: invoke("plugin:window|start_dragging"),
    gives: "accepted",
  },
  {
    name: "control: toggling the window's size is accepted",
    // Twice, so the window ends as it was.
    script: `const toggle = () => { ${invoke("plugin:window|internal_toggle_maximize")} };
      return toggle().then((first) => toggle().then((second) => first === second ? first : first + " " + second))`,
    gives: "accepted",
  },
  {
    name: "eval does not run",
    script: `try { return "ran: " + eval("1 + 1") } catch (error) { return error.name }`,
    gives: "EvalError",
  },
  {
    name: "an inline script does not run",
    script: `const script = document.createElement("script");
      script.textContent = "window.e6Ran = true";
      document.head.append(script);
      return window.e6Ran === true ? "ran" : "did not run"`,
    gives: "did not run",
  },
  {
    name: "there is no WebRTC in the page",
    script: `return ${webRtcIn("window")}`,
    gives: "undefined undefined",
  },
  {
    name: "there is no WebRTC in a frame without an address",
    script: webRtcInFrame(""),
    gives: "undefined undefined",
  },
  {
    name: "there is no WebRTC in an about:blank frame",
    script: webRtcInFrame(`frame.src = "about:blank";`),
    gives: "undefined undefined",
  },
];

/** It runs after all the others: if it is ever accepted, the app is gone. */
export const closing = invoke("plugin:window|close");

/** Ways out that change the page, so each one runs alone. They go to `url`. */
export const leaving = [
  { name: "location", script: "location.href = url" },
  {
    name: "link",
    script: `const a = document.createElement("a"); a.href = url; document.body.append(a); a.click()`,
  },
  {
    name: "form",
    script: `const form = document.createElement("form"); form.action = url;
      document.body.append(form); form.submit()`,
  },
];

/**
 * Where `leaving` goes. `url` is an expression, and `arguments[0]` is an address of the test.
 * `heardBy` says who receives a way that got through: a name that never exists does not load,
 * so the page stays, and only the proxy shows that it tried. `skips` are ways that cannot
 * get there even with the protections removed, so they would prove nothing.
 */
export const targets = [
  {
    name: "a site on this Mac",
    url: "arguments[0]",
    heardBy: "site",
    skips: [],
  },
  {
    name: "a name that never exists",
    url: "arguments[0]",
    heardBy: "proxy",
    // A click on a link connects to its host even when the page stays. The proxy holds it.
    skips: ["link"],
  },
  {
    name: "a page made in memory",
    url: `URL.createObjectURL(new Blob(["<p>made in memory</p>"], { type: "text/html" }))`,
    heardBy: "nobody",
    skips: ["form"],
  },
] as const;

const link = (rel: string) =>
  `const link = document.createElement("link"); link.rel = "${rel}"; link.href = url;
   document.head.append(link)`;

/** Ways out that leave the page where it is, so they run together. They go to `url`. */
export const quiet = [
  {
    name: "frame",
    script: `const frame = document.createElement("iframe"); frame.src = url;
      document.body.append(frame)`,
  },
  { name: "image", script: "new Image().src = url" },
  {
    name: "fetch",
    script: `fetch(url, { mode: "no-cors" }).catch(() => undefined)`,
  },
  { name: "beacon", script: `navigator.sendBeacon(url, "x")` },
  {
    name: "websocket",
    // The CSP refuses it with a throw. Anything else is a mistake in this script.
    script: `try { new WebSocket(url.replace("http", "ws")) } catch (error) {
      if (error.name !== "SecurityError") throw error }`,
  },
  { name: "stylesheet", script: link("stylesheet") },
];

/** The one connection that must arrive, at the proxy. It goes to `arguments[0]`. */
export const preconnect = `const url = arguments[0]; ${link("preconnect")}`;
