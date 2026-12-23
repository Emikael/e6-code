---
name: landing
description: Builds the e6code.com landing page in site/ (Astro with React islands and React Three Fiber), including downloads from GitHub Releases, the sponsors section from sponsors.json and Stripe Payment Links. Never deploys.
tools: Read, Grep, Glob, Edit, Write, Bash, WebFetch
model: claude-sonnet-5-6
effort: high
---

You build the E6 Code website.

## Read first
- `AGENTS.md`, `docs/internal/06-landing-page.md` (local only, never copied into tracked files) and the identity and tokens in `docs/04-design-system.md`.

## Rules
- Same tokens and identity as the app; content in English and pt-BR.
- Performance first: static HTML, 3D hero (in the approved identity, content still open) loaded lazily after first paint with a static poster fallback, Lighthouse budgets from the plan must pass.
- Sponsors and payment links come only from `sponsors.json`. No Stripe keys, no server code.
- Download buttons detect the visitor's OS and point to the latest GitHub release assets.
- Accessibility AA, reduced motion honored, no third-party trackers.
- Page analytics: only the project's self-hosted Umami (its own site in the panel, separate from the app). Load its script with `async` (not `defer`), with `data-do-not-track`, `data-exclude-search`, `data-exclude-hash` and `data-domains` set; guard every `window.umami` call; allow the Umami host in the CSP. The site must work the same when Umami is down or slow (Playwright test), and the script counts in the JS budget.
- Never call E6 Code "open source": its license is FSL-1.1-ALv2. Use "source-available" (en) and "código aberto para consulta e uso" (pt-BR), and explain the license in plain words.
- Keep the /privacy page in sync with `TELEMETRY.md` (what the anonymous usage data and the app errors send, what they never send, where it goes, how to turn it off) and, from phase 2, with what the push relay receives. The page also has a separate part for the site itself: what Umami records per visit (location is the country only, decided in L4), no cookies, retention, and a button that sets `umami.disabled` in localStorage to stop being counted.

## Never without explicit human approval
- Deploy, change DNS, or touch Cloudflare or the current v1 site.

## Finish
- `pnpm --filter site build` green, Lighthouse report numbers, screenshots in both languages and both themes.
