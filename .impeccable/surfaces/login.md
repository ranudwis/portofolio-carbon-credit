---
version: 1
slug: "login"
primary_target: "login"
related_targets: []
---

# Login

Scope: login surface at `/` plus the minimal post-login session landing at `/portfolio`. Visitor mode: Operate.

## Brief

- Audience: recruiters, hiring managers, and engineers evaluating this portfolio project.
- Job: understand what the app is and how its no-server architecture works, then enter the demo as a seeded tenant user in one click.
- Action: read the left-hand explanation, pick a seeded username on the right; the session opens and lives only in this tab.
- Proof and content: real seeded tenants and users read from browser IndexedDB through the wasm backend; honest limits (data local to this browser, login local to this tab); GitHub repository link.
- Constraints: left side carries the title, explanation, and GitHub link; right side lists tenants and their users and logs in on username click; Vue 3 + TypeScript + OpenVue, no network backend.

## Chosen direction

Clearing house passbook: a carbon clearing counter whose left side is a passbook cover in bottle-green security print with a procedural engraved guilloche seal, and whose right side is the open register on cool chalk stock with tabular serials, hairlines, and deep green ink. Acid lime is the signal mark; stamp red is reserved for error. Archivo variable is the voice; Azeret Mono carries serials and apparatus.

Memorable moment: clicking a username posts an "ENTERED" ink stamp onto that row before the session opens.

## Direction contract

THESIS: The login screen is a carbon clearing counter — a passbook cover facing an open register — refusing both the dark-green marketing split with a white form card and the soft botanical-photo login.
OWN-WORLD: Bottle-green security print with a code-generated engraved guilloche seal, cool chalk stock, ink-green type, acid-lime signal marks, stamp-red errors, hairline rules, Archivo grotesque display and Azeret Mono serials; standard buttons and lists, no ruled-paper table costume.
STORY: The visitor reads why there is no server, data is browser-local and login is tab-local, then recognises a seeded tenant and user on the register and clicks a username to stamp in.
FIRST VIEWPORT: Desktop 1440×900, asymmetric two-panel counter. Left ~46%: full-height bottle-green cover, seal mark and NO SERVER stamp top, two-line "Carbon credit portfolio" display at ~72px, short lead, three ruled specification rows (Server, Data, Session), GitHub link bottom. Right ~54%: chalk register with "Choose a demo user" heading, two tenant blocks (Main Company, Polluting Company) each holding one clickable signatory row, footer note that data is synthetic. Desktop and mobile keep the register legible and the stamp visible.
FORM: Clearing house passbook, candidate 4 of 7 grounded directions; seed: seed:aed1b4c405dd4d59.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Unresolved decisions

- Accessibility baseline assumed (keyboard operation, visible focus, semantic headings/lists, AA contrast); no product-specific requirement was available from the brief.
- The post-login workspace does not exist yet; `/portfolio` shows a session slip with sign out rather than fabricated features.
