---
version: 1
slug: "admin"
primary_target: "admin"
related_targets: []
---

# Admin panel

Scope: authenticated admin panel shell at `/portfolio` plus its reserved section placeholder routes. Visitor mode: Operate.

## Brief

- Audience: recruiters, hiring managers, and engineers evaluating this portfolio project, and the returning tenant admin using the workspace.
- Job: understand where every future module lives, confirm which tenant and tab-only session is open, and move between shell sections without confusing reserved space for finished features.
- Action: read the register index, open any reserved section to see its honest not-wired-yet sheet, and sign out from the account menu.
- Proof and content: real session facts from the existing auth store (tenant, user, username); no fabricated metrics or feature data; seven domain sections derived from `plan/entity.puml` and `README.md`, each labelled not wired.
- Constraints: Vue 3 + TypeScript + OpenVue components and theme preset, section routes are placeholders for later features, desktop sidebar collapses to an OpenVue Drawer on small screens, keep `/portfolio` as the post-login route.

## Chosen direction

The clearing counter becomes a working counter book: a full-height bottle-green passbook spine holds the seal, tenant block and grouped section index; a chalk-paper workspace carries a slim breadcrumb and account bar, a ruled page header, a register index of reserved sections, and a session slip with runtime facts. OpenVue Drawer, Button, Avatar, Breadcrumb, Menu, Card and Tag carry the interactive shell, restyled to the flat ink-and-paper system.

Memorable moment: the active section becomes an acid-lime index tab in the bottle-green spine, while register rows flood bottle green with a lime arrow on hover, echoing the login register.

## Direction contract

THESIS: The admin panel is the clearing counter's working ledger — a bottle-green passbook spine facing a chalk-paper workspace — refusing the generic dark-sidebar plus metric-card dashboard.
OWN-WORLD: Bottle-green full-field navigation spine with cropped guilloche seal, bone rules, acid-lime active index tab, chalk paper workspace, 2px ink structural rules, hairline register rows, OpenVue controls restyled with 2px corners and flat surfaces, Archivo headings and prose, Azeret Mono serials and labels; stamp red stays reserved for real errors.
STORY: A signed-in tenant user sees which tenant and tab-only session is open, scans the seven-section register index, and opens any section to find an honest not-wired-yet sheet; sign out lives in the account menu.
FIRST VIEWPORT: Desktop 1440×900: a 272px full-height green spine with brand seal, tenant block and grouped section nav; the paper workspace holds a 64px breadcrumb and account top bar, an "Overview" heading with its lead over a 2px ink rule, a left register index of seven reserved rows and a right session slip with runtime facts; mobile collapses the spine into an OpenVue Drawer.
FORM: The counter book, candidate 7 of 7 grounded structures; seed: seed:a2938c8854910219.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Unresolved decisions

- Features and data views for the seven sections are deliberately deferred; every section route renders the same not-wired-yet placeholder.
- Accessibility baseline assumed: keyboard-operable nav, drawer and account menu, visible focus, semantic landmarks and headings, AA contrast.
