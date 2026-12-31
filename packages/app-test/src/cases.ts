// What the page must not do (RNF-SEG-02), as data. Every script is a function body.

/**
 * Asks Tauri for each command in `arguments[0]` and gives the ones that it did not refuse.
 * Only its own refusal counts, and it starts with the command's name: a missing argument, or
 * a command that says "not allowed" itself, means that the page was allowed to ask.
 */
export const askFor = `return Promise.all(arguments[0].map((command) => {
  const name = command.replace(/^plugin:(.+)[|]/, "$1.");
  return __TAURI_INTERNALS__.invoke(command).then(() => command, (error) =>
    String(error).startsWith(name + " not allowed") ? null : command);
})).then((all) => all.filter(Boolean))`;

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
    // The cases below try one way each. This one reads the whole policy, so a source that
    // none of them tries shows too. Tauri adds the hash and the second 'self'.
    name: "the CSP is the approved one",
    script: `return new Promise((done) => {
      document.addEventListener("securitypolicyviolation", ({ originalPolicy }) =>
        done(originalPolicy.replace(/'sha256-[^']+'/g, "'sha256'").split("; ").sort()), { once: true });
      setTimeout(() => done("no CSP refused an image from outside"), 1000);
      new Image().src = "http://127.0.0.1:9/";
    })`,
    gives: [
      "base-uri 'none'",
      "connect-src ipc: http://ipc.localhost",
      "default-src 'none'",
      "font-src 'self'",
      "form-action 'none'",
      "frame-ancestors 'none'",
      "img-src 'self'",
      "script-src 'self' 'self' 'sha256'",
      "style-src 'self'",
    ],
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

const link = (rel: string) =>
  `const link = document.createElement("link"); link.rel = "${rel}"; link.href = url;
   document.head.append(link)`;

const location = { name: "location", script: "location.href = url" };
const click = {
  name: "link",
  script: `const a = document.createElement("a"); a.href = url; document.body.append(a); a.click()`,
};
const form = {
  name: "form",
  script: `const form = document.createElement("form"); form.action = url;
    document.body.append(form); form.submit()`,
};

/** Where a way out goes, as an expression. `tag` names the try, and whoever gets it sees it. */
export const toSite = `(site + "/" + tag)`;
/** The navigation guard knows this name: `just dev` loads its page from there. */
export const toSiteByName = `${toSite}.replace("127.0.0.1", "localhost")`;
/** It never exists, so nothing loads, and only the proxy sees who tried. */
export const toNoName = `"https://" + tag + ".e6-probe.invalid"`;

/**
 * Ways out that change the page, so each one runs alone. A way is missing from a target when
 * it cannot get there even with the protections removed, or when, like a link to a name that
 * never exists, it connects to the host even with all of them. It would prove nothing.
 */
export const leaving = [
  { target: "a site on this Mac", url: toSite, ways: [location, click, form] },
  { target: "the same site, by name", url: toSiteByName, ways: [location] },
  { target: "a name that never exists", url: toNoName, ways: [location, form] },
  {
    target: "a page made in memory",
    url: `URL.createObjectURL(new Blob(["<p>made in memory</p>"], { type: "text/html" }))`,
    ways: [location, click],
  },
];

/** Ways out that leave the page where it is, so they run together. They go to the site. */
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

/** The one connection that must arrive, at the proxy. */
export const preconnect = link("preconnect");
