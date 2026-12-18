---
name: Carbon credit portfolio
description: A carbon clearing counter login and counter-book admin panel for a Rust-to-WebAssembly portfolio app that runs entirely in the browser.
colors:
  ledger: "#0b3a2d"
  ledger-deep: "#072a21"
  ledger-line: "rgba(214, 233, 206, 0.22)"
  on-ledger: "#eef4e4"
  on-ledger-muted: "#b9ccbe"
  signal: "#d8f25c"
  paper: "#f2f4ec"
  ink: "#111d17"
  ink-soft: "#3e5047"
  rule: "rgba(17, 29, 23, 0.16)"
  stamp: "#b53822"
typography:
  display:
    fontFamily: "Archivo, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "clamp(3rem, 5vw, 4.5rem)"
    fontWeight: 760
    lineHeight: 0.93
    letterSpacing: "-0.032em"
  headline:
    fontFamily: "Archivo, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "clamp(1.85rem, 2.6vw, 2.25rem)"
    fontWeight: 720
    lineHeight: 1.05
    letterSpacing: "-0.03em"
  title:
    fontFamily: "Archivo, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 700
    lineHeight: 1.5
    letterSpacing: "-0.01em"
  body:
    fontFamily: "Archivo, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.55
  label:
    fontFamily: "Azeret Mono, ui-monospace, 'SFMono-Regular', Menlo, monospace"
    fontSize: "0.6875rem"
    fontWeight: 600
    lineHeight: 1.5
    letterSpacing: "0.12em"
  serial:
    fontFamily: "Azeret Mono, ui-monospace, 'SFMono-Regular', Menlo, monospace"
    fontSize: "0.9375rem"
    fontWeight: 600
    lineHeight: 1.5
    letterSpacing: "-0.015em"
rounded:
  default: "2px"
  stamp: "3px"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "5": "24px"
  "6": "32px"
  "7": "48px"
  "8": "56px"
components:
  button-primary:
    backgroundColor: "{colors.ledger}"
    textColor: "{colors.on-ledger}"
    rounded: "{rounded.default}"
    padding: "8px 12px"
  button-outline-on-ledger:
    backgroundColor: "transparent"
    textColor: "{colors.on-ledger}"
    rounded: "{rounded.default}"
    padding: "10px 14px"
  user-row:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    typography: "{typography.serial}"
    rounded: "{rounded.default}"
    padding: "14px 16px"
    height: "68px"
  user-row-active:
    backgroundColor: "{colors.ledger}"
    textColor: "{colors.on-ledger}"
    typography: "{typography.serial}"
    rounded: "{rounded.default}"
    padding: "14px 16px"
    height: "68px"
  session-slip:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.default}"
    padding: "22px"
  admin-spine:
    backgroundColor: "{colors.ledger}"
    textColor: "{colors.on-ledger}"
    rounded: "{rounded.default}"
    padding: "24px 16px 20px"
    width: "272px"
  admin-nav-active:
    backgroundColor: "{colors.signal}"
    textColor: "{colors.ledger-deep}"
    typography: "{typography.title}"
    rounded: "{rounded.default}"
    padding: "8px 10px"
  admin-register-row:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.default}"
    padding: "12px 14px"
---

# Design System: Carbon credit portfolio

## Overview

**Creative North Star: "The Clearing Counter"**

The product is a carbon credit registry with a server that lives in the browser, so its entry surface is a clearing counter: a bottle-green passbook cover facing an open register on cool chalk paper. Ink, rules, serial numbers and one rubber stamp do the work. Nothing floats, glows, or blurs; depth is carried by paper contrast, hairline rules and the single stamp that lands when a demo user is clicked. After login the same counter becomes a working counter book: the bottle-green passbook spine holds the navigation, and the chalk-paper workspace holds the register index and session slip.

The voice is official security print crossed with a working product: Archivo speaks in a tight, heavy grotesque for the display and prose; Azeret Mono carries tenant IDs, usernames, field labels and the microprint band. The anti-reference is the category default of a dark-green marketing panel with a white login card, or a soft botanical photograph behind glass — neither appears here. The admin panel refuses the generic dark-sidebar plus metric-card dashboard in the same way: no fabricated charts or widget grids stand in for unwired features.

**Key Characteristics:**
- Asymmetric two-panel counter: full-height bottle-green cover (46%) and chalk register on login; 272px bottle-green spine and chalk workspace in the admin shell.
- Code-generated engraved guilloche seal on the login cover and cropped in the admin spine; double-rule certificate frame as the cover's material.
- Acid-lime signal marks used sparingly — active admin index tab, focus rings, hover fills; stamp red reserved for errors and the ENTERED stamp.
- Flat ink surfaces, 1px hairlines, 2px corners, OpenVue controls themed through `ClearingPreset` in `frontend/src/theme.ts`, and standard list/button vocabulary.
- Two authored moves inside one grammar: the sign-in stamp landing on the login row, and the active admin section settling into an acid-lime index tab while register rows flood bottle green on hover.

## Colors

A committed two-field palette: bottle-green ledger cover against cool chalk paper, with lime as the single signal and red used only as ink stamp.

### Primary
- **Bottle-Green Ledger** (`#0b3a2d`): the full-height login cover, the admin navigation spine and mobile Drawer, the hover fill of register rows, avatar fills, and the primary button fill. It owns 30–45% of the login viewport and a fixed 272px column (304px Drawer) in the admin shell.
- **Deep Ledger** (`#072a21`): text on an acid-lime fill (active admin nav index tab, GitHub link hover, theme highlight), and the selection text color on lime.

### Secondary
- **Acid-Lime Signal** (`#d8f25c`): seal mark, title period, Server/Data/Session labels, hover action label and arrow, active admin navigation row, admin focus ring on green, avatar initials on ledger, and the portfolio brand mark. Never more than a small fraction of the screen.
- **Stamp Red** (`#b53822`): the ENTERED stamp ink, sign-in error label/border tint, and the error-state heading. Never decorative.

### Neutral
- **Cool Chalk Paper** (`#f2f4ec`): login register ground, admin workspace and top bar, Session slip and Reserved sheet ground, and Theme surface 50.
- **Ink Green** (`#111d17`): primary text and 2px register rules on paper.
- **Soft Ink** (`#3e5047`): secondary text, tenant metadata, action labels and footnotes on paper.
- **Bone** (`#eef4e4`): primary text, rules and link chrome on the green cover.
- **Muted Bone** (`#b9ccbe`): secondary copy and spec body text on the green cover.
- **Rule** (`rgba(17, 29, 23, 0.16)`): row and section hairlines on paper.
- **Guilloche Line** (`rgba(214, 233, 206, 0.22)`): the engraved seal strokes on the green cover.

### Named Rules
**The Committed Field Rule.** Green is a full field, not a sprinkle of accents. If a new surface needs identity, start from a green or paper field before adding strokes. Admin navigation lives on a full bottle-green spine; workspaces stay on chalk paper.

**The Stamp Reserve Rule.** Stamp red appears only on an ink stamp or an error; lime appears only as a signal mark, focus, or hover/selected fill (the active nav row is the largest allowed lime fill, one row high). Stamp red is absent from the admin shell until a real error state exists.

## Typography

**Display Font:** Archivo (variable weight 100–900, width 62–125%), self-hosted woff2
**Body Font:** Archivo
**Label/Mono Font:** Azeret Mono (variable weight 100–900), self-hosted woff2

**Character:** A squat, confident American grotesque for the certificate voice, paired with a wide geometric mono for serials and apparatus. There is no serif anywhere; the print feeling comes from rules, mono labels and engraving rather than old-style letterforms.

### Hierarchy
- **Display** (760 weight, `clamp(3rem, 5vw, 4.5rem)`, line-height 0.93, tracking -0.032em, stretch 102%): the two-line "Carbon credit portfolio." title on the cover, 72px at 1440. Mobile steps to `clamp(2.6rem, 8vw, 3.6rem)` and `clamp(2.35rem, 11.5vw, 3rem)`.
- **Headline** (720 weight, `clamp(1.85rem, 2.6vw, 2.25rem)`, line-height 1.05, tracking -0.03em): register heading "Choose a demo user"; the session slip heading uses the same voice at `clamp(1.75rem, 3vw, 2.25rem)`.
- **Title** (700 weight, 1.0625rem, tracking -0.01em): tenant names in the register.
- **Body** (400 weight, 0.9375rem / 1.55; cover lead 1.0625rem / 1.55; spec copy 0.9rem / 1.55): explanatory copy and state text, capped at 44–48ch.
- **Label** (Azeret Mono, 600 weight, 0.6875rem, 0.12–0.14em tracking, uppercase): field labels, actions, SLIP fields, metadata. The tenant meta line stays lowercase with 0.06em tracking.
- **Serial** (Azeret Mono, 600 weight, 0.9375rem, tracking -0.015em): clickable usernames; steps to 0.8125rem below 520px.
- **Microprint** (Azeret Mono, 0.5625rem, 0.16em tracking, uppercase, 62% bone, masked fade): decorative cover footer band, `aria-hidden`.
- **Admin page title** (Archivo, 720 weight, 1.875rem / 30px, line-height 1.1, tracking -0.028em): `Overview` and reserved-section headings, separated from the workspace by a 2px ink rule; the lead below is 0.9375rem / 1.55 soft ink, max 62ch.
- **Admin section title** (Archivo, 700 weight, 1.0625rem, line-height 1.4, tracking -0.01em): Register index, Session, Runtime; 1.375rem / 720 for the reserved-sheet statement.
- **Admin UI text** (Archivo, 500–650 weight, 0.875rem nav links and 0.8125rem summaries, 0.9375rem / 650 register-row titles): standard UI prose, never in mono. Azeret Mono stays on tenant IDs, usernames, breadcrumb, nav group labels, session/runtime field labels, stamps, metadata counts and avatars initials.

### Named Rules
**The Mono Is Apparatus Rule.** Azeret Mono is only for serials, IDs, labels, usernames and microprint. Prose, headings and buttons' human words stay in Archivo.

## Layout

The login is a CSS grid `minmax(480px, 46%) minmax(0, 1fr)` at a minimum of 100vh. The cover column is a flex column: brand row at top, title/lead/spec block, GitHub link and microprint pushed to the bottom with `margin-top: auto`; padding `clamp(34px, 3.8vw, 56px)`. A double-rule frame sits 14px inside the cover edge (4px between rules). The register column centers its 600px-wide content block vertically with `margin-block: auto`, padding `clamp(28px, 4vw, 56px) clamp(24px, 5vw, 80px) 28px`.

The spec list is a 72px label + text grid with 16px gap, 13–14px vertical padding, and hairline bone rules between rows. Tenants stack with 30px gaps. Each tenant header ends in a 2px ink rule; user rows are 68px minimum, 14px × 16px padding, separated by 1px rules, username over name on the left and the mono action + arrow on the right.

Below 960px the grid becomes a single column with the cover first ([cover content], then register), paddings tighten (cover 30px 28px 34px; register 34px 28px 28px), the seal shrinks to 420px and is cropped at the bottom-right, and the microprint hides. Below 520px the cover frame simplifies to a single 8px-inset rule and type/padding compress further.

The post-login admin panel is a two-column grid `272px minmax(0, 1fr)` at a minimum of 100vh. The left spine is sticky at 100vh/100dvh with the brand row, tenant block, grouped navigation (Overview + Register, Credits, Administration) and footer stamp anchored at the bottom; the nav list scrolls inside the spine when the viewport is short. The right workspace has a sticky 64px paper top bar (Breadcrumb left, account trigger right) over a centered max-1180px page area with `32px 40px 48px` padding. The Overview places a register index (left, 1.5fr) beside the Session slip and Runtime spec (right, 0.95fr, min 320px); below 1200px the side column moves under the index and splits into two columns, below 760px it stacks. At 1024px and narrower the spine leaves the grid and moves into a left OpenVue Drawer (`min(86vw, 304px)`) opened from a top-bar menu button; the brand mark appears in the top bar. Below 640px the account text hides (avatar and chevron remain), paddings tighten to 16px, and the Session/Runtime rows use a 74px label column.

## Elevation & Depth

Flat by default. The login has no box shadows at all; depth comes from the green/paper split, the double-rule certificate frame, the 2px ink tenant rules, and the paper chip that carries the ENTERED stamp over a darkened user row. The admin workspace is flat the same way: hairlines, 2px structural rules and border framing carry its sheets. Shadows appear only to lift floating layers above the paper.

### Shadow Vocabulary
- **Slip ambient** (`0 24px 48px -36px rgba(7, 42, 33, 0.55)`): the Session slip card on the admin Overview only.
- **Overlay pop** (`0 18px 36px -24px rgba(7, 42, 33, 0.6)`): OpenVue Menu account popup and navigation overlays, set through ClearingPreset.
- **Drawer lift** (`0 24px 48px -24px rgba(4, 19, 15, 0.72)`): the mobile navigation Drawer.

## Shapes

Corners are nearly square: `2px` on buttons, links, rows, panels, inputs, tags, cards and menu items (`--radius`). The OpenVue ClearingPreset remaps primitive radii to `0 / 2px / 2px / 2px / 3px / 4px` so overlays stay nearly square too. Everything else is a 1px hairline or a 2px structural rule. Nothing rotates. The brand mark is a 28px seal (26px in the admin spine, 22px in the mobile top bar): two concentric rings, a hexagon carbon ring, four cardinal ticks and a center dot. Icons are authored 24px-viewBox SVGs with 1.5px strokes, round caps/joins (`UiIcon.vue`).

## Components

### Buttons
- **User row (primary action):** full-width transparent button, 68px min height, 14px 16px padding, 2px radius, ink text. Username in Azeret Mono 15px over name in Archivo 13px soft ink; right action is mono 11px "SIGN IN" + 15px arrow. Hover/active fills bottle green, primary text turns bone, secondary turns muted bone, action turns lime, arrow slides 3px right. Focus-visible: 2px ledger outline at 2px offset.
- **Signing state:** the active row keeps the bottle-green fill, shows "Signing in" in the action slot, and other rows dim to 0.45 while disabled. Sign-in proceeds immediately with no stamp or delay.
- **GitHub link (outline on cover):** transparent with 1px 34%-bone border, 2px radius, 10px 14px padding, 14px/600 bone text, 17px GitHub mark and 14px external arrow. Hover fills acid lime with deep ledger text and moves the arrow 2px up/right. Focus-visible: 2px lime outline.
- **Text button (state recovery):** bottle-green fill, bone text, 8px 12px padding, 2px radius, 13px/600; hover reverses to transparent with ledger text. Used for "Try again" and "Load demo data".
- **Sign out (account menu):** OpenVue Menu item inside the account popup, 13px/600 ink label, 2px radius; focus/hover fills paper `#e7ebdf` with deep ledger text. Not destructive ink, no red.
- **Back to overview (admin button):** bottle-green fill, bone text, 1px ledger border, 2px radius, 9px 14px padding, 13px/600, 16px arrow-left icon; hover reverses to transparent with ledger text.
- **Menu toggle and drawer close (admin icon buttons):** 36px / 34px square with 1px rule or ledger-line border, 2px radius, transparent fill, 18px menu icon or 16px close icon; hover fills ledger/bone. Focus-visible 2px ledger or lime outline. Icon-only buttons carry `aria-label`.

### Chips and labels
- **RESERVED mark:** OpenVue Tag restyled as a plain inline label — 1px border at 40% ledger, 2px radius, transparent fill, Azeret Mono 0.625rem/600 uppercase, 0.12em tracking, padding 4px 8px 3px, ledger text, no rotation.

### Cards / Containers
- **Tenant block:** no card shell. Header is tenant name (17px/700) + mono meta (`tenant-main / 1 user`) over a 2px ink rule; the user list below carries a 1px bottom rule per row.
- **Sign-in error alert:** 1px border `rgba(181, 56, 34, 0.42)`, 6% stamp tint fill, 2px radius, 12px 14px padding, mono uppercase stamp label; no side stripe.
- **Session slip (admin Overview):** OpenVue Card with 1px solid ink border, 2px radius, 22px padding (18px below 480px), slip ambient shadow, no extra Card shadow; header `Session` over a 2px ink rule; field rows in an 82px label + value grid with hairline rules (74px below 480px).
- **Reserved sheet (section placeholder):** OpenVue Card, flat paper ground, 1px `--rule` border, 2px radius, max-width 780px, 26px 28px padding (20px below 480px), no shadow; statement title 1.375rem/720 with RESERVED Tag at the right, one scope paragraph plus one shell note, and the Back to overview button. It must read as deliberately reserved, never as a loaded feature.

### OpenVue admin shell
- **Theme preset:** `ClearingPreset` (`frontend/src/theme.ts`) extends Aura via `definePreset`: primary scale mapped to bottle green and bone, surface scale mapped to chalk paper and ink greens, focus ring 2px ledger, near-square radii, paper-tinted form fields/overlays, shadowless flat Card, square Avatar in ledger with lime mono initials. `main.ts` loads it with `ripple: false` and `darkModeSelector: 'none'`.
- **Navigation spine:** OpenVue Drawer content on mobile, sticky aside on desktop; 272px wide, bottle-green ground, cropped guilloche seal at bottom-right, brand row (26px lime seal + product name + LOCAL REGISTER mono), tenant block between ledger hairlines, then grouped nav. Nav link: 38px min height, 10px horizontal padding, 2px radius, 17px icon, 14px/500 muted bone; hover adds 8% bone fill + reveals arrow; active row fills acid lime with deep ledger text, 650 weight and visible arrow. Group labels are Azeret Mono 10px/600, 0.14em tracking, 86% muted bone. Footer holds a 9px mono `LOCAL REGISTER · INDEXEDDB CARBON` line.
- **Top bar:** 64px (58px mobile) paper bar, 1px rule bottom; OpenVue Breadcrumb with custom RouterLink items and `/` separator in mono 11px/600 uppercase; OpenVue Button account trigger with 32px square ledger Avatar (lime mono initials), two-line name/username, 14px chevron rotating 180deg on open; hover adds paper fill `#e7ebdf` and rule border. On mobile, text hides and the brand mark + menu button appear.
- **Account menu:** OpenVue Menu popup (2px radius, paper `#fafbf6`, 1px 24%-ink border, overlay pop shadow). Start slot shows tenant identity block with avatar, name, mono username and mono uppercase tenant; default Menu item `Sign out` calls logout and pushes to login. Escape closes and returns focus to the trigger.
- **Register index row:** OpenVue/router link row in the paper workspace; 64px min height, 12px 14px padding, 2px radius, 20px icon, 15px/650 title over 13px soft-ink summary, 16px arrow. Hover/active floods bottle green, title turns bone, summary muted bone, icon and arrow acid lime, arrow slides 3px right (hover styles gated to `hover: hover`). Focus-visible: 2px ledger outline at 2px offset. Register index header carries `N sections / 0 wired` mono meta over a 2px ink rule.
- **Runtime spec:** no card shell; 2px ink section rule, 82px mono label + 13px soft-ink text rows with hairline rules; same grid as Session slip.
- **Motion:** hover/state transitions 160–180ms `ease-swift`; mobile Drawer 220ms; Menu overlay uses Aura anchored overlay; all transitions and Drawer/Menu animations are disabled under `prefers-reduced-motion`.

### Brand and signature
- **Brand mark (28px SVG):** double ring seal with hexagon carbon ring, cardinal ticks and center dot; inherits currentColor. Lime on the login cover and admin spine, ledger ink in the mobile top bar (26px in the spine, 22px in the top bar).
- **Guilloche seal:** generated at runtime by `GuillocheSeal.vue` from 18 wavy ring specifications (viewBox 640), drawn in guilloche line color, absolutely positioned and cropped at the cover's bottom-right (login) and the spine's bottom-right (380px, admin).

## Do's and Don'ts

### Do:
- **Do** keep bottle green as a full field and cool chalk paper as the opposing field; use `#0b3a2d`, `#f2f4ec`, `#eef4e4`, `#111d17` as the four anchors.
- **Do** put serials, usernames, IDs, form labels and microprint in Azeret Mono; keep all prose and headings in Archivo.
- **Do** reserve stamp red for the ENTERED stamp and real errors, and acid lime for focus/signal/hover fills.
- **Do** keep the user list as a standard accessible list of buttons with hover, focus-visible, disabled, loading, error and empty states.
- **Do** state the product's constraints plainly in copy (synthetic seeded data, browser-local storage, tab-only session).
- **Do** honor `prefers-reduced-motion` by disabling the stamp animation and shortening the stamp beat; the admin shell disables Drawer/Menu animations and transitions too.
- **Do** build admin controls from OpenVue (Button, Avatar, Breadcrumb, Menu, Card, Tag, Drawer) and keep their look governed by `ClearingPreset` plus scoped overrides; use a custom semantic `<nav>` of RouterLinks only where OpenVue Menu would lose native link semantics.
- **Do** keep every unwired section honest: a reserved route shows the Reserved sheet and Back to overview, never invented metrics, charts or actions.
- **Do** move focus into the mobile Drawer on open (close button), restore it to the top-bar menu button after hide, and return menu focus to its trigger on Escape.

### Don't:
- **Don't** turn the register into ruled ledger paper or a fake table costume; rows are ordinary buttons/links on a clean grid.
- **Don't** add gradients, glass blur, glowing edges, rounded cards or shadows to the login or admin workspace; flat security print carries the surfaces. Only the Session slip and floating OpenVue layers cast the recorded shadows.
- **Don't** use red for decoration or lime for large fills/body text; in the admin shell lime is the active row fill, focus ring, hover fill and avatar initials only, never body text on paper.
- **Don't** use serif display faces, warm cream grounds, or botanical photography — the world's confirmed anti-reference.
- **Don't** let microprint or decorative guilloche lines carry essential information or drop below readability for real content.
- **Don't** use colored side stripes over 1px or Unicode glyphs as icons; icons are authored SVGs with 1.5px strokes.
- **Don't** turn the admin Overview into a dashboard shell: no metric-card grids, hero numbers, fake sparklines, nested cards or decorative kickers. A register index, a flat Session slip and a Runtime spec are enough until real features arrive.
- **Don't** use OpenVue's default rounded/slate Aura surfaces inside this world; any new OpenVue component must be brought through ClearingPreset or scoped overrides before it ships.
