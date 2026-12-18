---
version: 1
slug: "admin"
primary_target: "admin"
related_targets: []
---

---
version: 1
slug: "admin"
primary_target: "admin"
related_targets: []
---

# Admin panel

Scope: authenticated admin panel shell at `/portfolio` plus its credit overview and reserved section placeholder routes. Visitor mode: Operate.

## Brief

- Audience: recruiters, hiring managers, and engineers evaluating this portfolio project, and the returning tenant admin using the workspace.
- Job: read the tenant's holding and retired credit position by project and vintage report, follow credit additions and subtractions over time, and — when granted `ProjectComponentManage` — see where project components sit on OpenStreetMap; understand which sections remain reserved.
- Action: read the two credit totals and their lot detail, read the credit movement line chart and signed movements ledger, inspect project polygons if the role is held, open a reserved section, and sign out from the account menu.
- Proof and content: real tenant ledger facts derived from the seeded IndexedDB stores through wasm endpoints — holding and retired balances per account-project-component, vintage from `issuance_project_component -> issuance -> report.created`, transaction movements with signed holding/retired deltas, and project component GPS polygons for the tenant. No fabricated metrics.
- Constraints: Vue 3 + TypeScript + OpenVue components and theme preset, Rust wasm backend with IndexedDB only, no chart or map library dependency, desktop sidebar collapses to an OpenVue Drawer on small screens, keep `/portfolio` as the post-login route. Map section renders only for users holding the new `ProjectComponentManage` role. Existing browser databases must be reset for new seed rows.

## Chosen direction

The clearing counter becomes a working credit ledger: the Overview opens with a full bottle-green position band holding two oversized bone credit totals — Holding credit and Retired credit — each over a ledger of project, component and report-vintage lots; below on chalk paper sits a stepped credit movement line chart paired with a signed additions/subtractions ledger, then a role-gated project map of OpenStreetMap figures with authored polygon overlays. The bottle-green spine, chalk paper, 2px ink rules, hairline rows, acid-lime active tab and OpenVue shell stay intact.

Memorable moment: the oversized bone totals on the full green band, then the movement line stepping up at issuance and down at transfer and retirement beside the signed ledger.

## Direction contract

THESIS: Overview is the clearing counter's open credit position — a full bottle-green balance spread with two oversized credit totals over their project/vintage lots, then a paper movement ledger whose line adds and subtracts — refusing metric-card dashboard grids.
OWN-WORLD: Bottle-green full-field position band with bone totals, acid-lime mono labels and ledger-line rules; chalk paper workspace; 2px ink section rules and hairline rows; authored SVG stepped line chart; flat paper-framed OpenStreetMap tiles with ledger-green polygon overlays; Archivo display numbers and prose, Azeret Mono apparatus.
STORY: A tenant user reads holding and retired totals at a glance, traces each to project, component and report vintage, sees every issuance, transfer and retirement as an addition or subtraction on the running balance chart and signed ledger, and — only with ProjectComponentManage — sees project component polygons on OpenStreetMap.
FIRST VIEWPORT: Desktop 1440×900: 272px green spine, paper top bar, "Overview" heading over a 2px rule; a full-width bottle-green position band with Holding credit and Retired credit columns, each an oversized bone total above project/vintage lot rows; below on paper, a Credit movement section with a stepped line chart beside a signed movements ledger; role-gated Project map below; mobile collapses the spine into a Drawer and stacks the columns, chart and ledger.
FORM: Local extension of the established counter-book admin surface; seed: seed:a2938c8854910219.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Unresolved decisions

- Routes for the six module sections remain not-wired-yet placeholders.
- Seed data adds a retirement transaction so the retired position and subtraction path are populated; existing local databases must be reset to receive it.
- Accessibility baseline assumed: keyboard-operable nav, drawer and account menu, visible focus, semantic landmarks and headings, AA contrast, chart described by text and signed movement ledger, map alternatives given as text and polygon coordinates.
