# Sine qua non (Rust)

An **independent, from-scratch Rust rewrite** of the core of the curve plotter
**Sine qua non** — the historical French (Delphi) software created by
**Patrice Rabiller** in 2004 and co-written by **Patrick Pradeau** since 2010,
built for mathematics teachers and their students.

> This repository is not the original project: it is a brand-new program
> written from zero (no Delphi code reused). The original Sine qua non is
> still downloadable from
> [Patrice Rabiller's website](http://www.patrice-rabiller.fr/SineQuaNon/menusqn.htm).

**Readme en français : [README.md](README.md)**

![Example](docs/exemple.png)

## v0.4 status — statistics: data series at one variable (module v0.4)

The **statistics** module (single-variable data series) is ported, with the
rendering tuned against the figures of the original v2.9.4 manual
(histogram, frequency polygon, box plot, bar chart, Henry line).

| Included | Details |
|---|---|
| Series | histogram of classes (area ∝ frequency), cumulative frequency polygon, box plot (± quartiles/deciles), bar chart, Henry line (probability law) |
| Rendering | legend « 🟩 = 1,0 % », **dashed** grid of minor squares 5 × 5 mm, grey axis numbers, ticks crossing the axis, quartile chutes, numbered French values |
| Interface | statistics window (bilingual FR/EN), Calculs panel (n°, total) |

**Not yet included** (roadmap, one release per module) :
weighted trees, sequences, extrema/zeros, LaTeX expressions, BMP/GIF/EMF/EPS
exports, Bézier curves, printing, preferences.

## v0.5 status — probability: probability laws (module v0.5)

The **probability** module is ported: probability laws (normal, binomial,
Poisson, exponential) are modelled with their density (pdf) and cumulative
distribution (cdf) functions, and the "Probability law" style traces the
density on its own axis (default law: normal fitted on the data, like the
Henry line).

| Included | Details |
|---|---|
| Laws | normal (μ, σ), binomial (n, p), Poisson (λ), exponential (λ) — pdf/cdf, P(X = k) |
| Rendering | density curve normalized to its peak + legend "Law … : μ = …, σ = …" |
| Interface | "Probability law" style (statistics window), Calculs panel |

## v0.9 status — probability trees (module v0.9)

The weighted-tree module (manual p. 62–64) is ported: the code / name /
probability grid, levels of equal width, terminals spread evenly, Ω at
the root, « no grid ».

| Included | Details |
|---|---|
| Data | branch list `BrancheArbre { code, nom, proba }` (code 3× = 1st level, 32 = 2nd branch issued from 3, 341 = 1st issued from 34…) |
| Names | free text; `&` prefix = horizontal bar above the name (Ā) |
| Probabilities | decimal number or any text (0.5 ; p ; 1 p) |
| Layout | levels of equal width across the page, terminals sorted alphabetically, equal vertical spacing, parents = mean of children, root = mean of level 1 |
| Options | Ω (universe of us), « Effacer la grille et les axes » (checked by default = opaque full-page background), colour, thickness |
| Interface | « Probability trees » side-panel section + editor (code/name/probability grid, manual example, levels/leaves preview) |

## v0.8 status — 2-variable statistics (module v0.8)

The scatter plot / regression module (manual p. 52–54) is ported: the
couple table (xᵢ, yᵢ, nᵢ), 8 regression kinds, variable roles and the
Calculs panel (covariance, correlation, corrected correlation).

| Included | Details |
|---|---|
| Data | weighted couples (xᵢ, yᵢ, nᵢ — count 1 by default) |
| Regressions | linear, logarithmic, exponential, power, Mayer (adjustable k), degree-2–4 polynomials, « no curve » |
| Variable | roles y = f(x) / x = f(y) |
| Calculus | weighted moments (x̄, ȳ, σx, σy), covariance, linear r, corrected r per nature |
| Rendering | scatter (red disks, page coordinate system) + coloured curve + French-formatted equation caption |
| Interface | « 2-var. series » side-panel section + full editor |

## v0.7 status — numeric sequences, full parity (module v0.7)

The **numeric sequences** module reaches parity with the original (manual
p. 75–76): sequences `u_n = f(n)` (staircase) and recurrence sequences
`u_{n+1} = f(u_n)` (spider web) are entered **using the variable x** as in
the original, with adjustable first index and first term.

| Included | Details |
|---|---|
| Sequences | `u_n = f(n)` (explicit) and `u_{n+1} = f(u_n)` (recurrence) |
| Variables | `x` (original syntax); v0.6 `n`/`u` still accepted |
| Settings | first index n₀ and first term u₀ (default 0, as in the original) |
| Rendering | staircase (explicit); spider web: `y = x` diagonal, `y = f(x)` curve, cobweb — in the page's coordinate system |
| Interface | « Suites » side-panel section: add, edit, hide, delete |

## v0.3 status — sign and variation tables

| Included | Details |
|---|---|
| Curves | functions `y = f(x)`, parametric curves, polar curves |
| Axes | arbitrary origin, unit in mm, linear **or logarithmic** scales |
| Grid | **5 × 5 mm** minor squares like the original, page up to A0 |
| Points | placed on any curve (function, parametric, polar) with displayed coordinates |
| Tangents | at a point of a function — numeric derivative (central differences), displayed `y = mx + p` equation |
| Integrals | **hatched** areas between the curve and the x-axis, displayed `∫ ≈` value (trapezoid rule) |
| **Tables** | **text code faithful to the original**: cells `[a:b:c]`, separators `|` `\|\|` `\|0` `0`, single-bar fallback, arrows `/:>` `\:>` `_>`, hatching `//`, macros `\infty` `\sqrt{}` `\frac{a}{b}` `\array{}` `\text{}` `\left\|` — rendered with bars **per row**, zeros **on** the bars, values **centred on** the boundaries, stretched arrows with clearance; the original's 10 examples included (`Var1…Var8`, `Sgn`, `Abs`) |
| **Generator** | **“⚡ From a curve”**: zeros of f′ by scanning + bisection, signs, f values at critical points and endpoints, arrows — generated code remains **editable** |
| Interface | graphical (egui), **bilingual English / French** (selector, persisted), wheel = zoom, drag = pan, auto-saved session (curves + language + annotations **+ tables**) |
| Export | **SVG** (mm, printable 1:1, vector labels and hatching) and **PNG** (hatching, markers, bitmap text) — tables included |
| Analysis | calculator syntax, implicit multiplication (`2x`, `3sin(x)`), asymptote clipping |

**Not yet included** (roadmap, one module per release): weighted
probability trees, sequences, extrema/zeros, LaTeX expressions,
BMP/GIF/EMF/EPS export, Bézier curves, printing, global preferences.

## Installation

### Linux — any distribution (one line)

```bash
curl -fsSL https://raw.githubusercontent.com/devfrp/sinequanon/main/install.sh | bash
```

- The **gnu** build (dynamic glibc linking) is installed first: the graphical
  interface works (wayland/GL loaded dynamically); the **static musl** binary
  is a fallback, with an opt-in `--static` flag for servers/containers
  (CLI only — a 100% static binary cannot load the graphics libraries).
- SHA-256 checksum verified automatically; installs into `/usr/local/bin`
  (or `~/.local/bin` without root).
- **Public** repository: no token needed. On a private mirror, prefix the
  `curl` with `GITHUB_TOKEN=…` (or run `gh auth login`).
- Alternatives: `curl … | bash -s -- --bin-dir ~/bin`, `--version v0.2.0`
  or `--static`.

> If the `raw.githubusercontent.com` CDN serves you a stale script (rare but
> seen), bypass it:
> `curl -fsSL -H "Accept: application/vnd.github.raw" https://api.github.com/repos/devfrp/sinequanon/contents/install.sh | bash`

### Windows — `.exe`

Download `sinequanon-windows-x86_64.exe` from the
[Releases](https://github.com/devfrp/sinequanon/releases) page (MSVC build
automated by GitHub Actions).

### macOS — universal binary

Download `sinequanon-macos-universal.tar.gz` (arm64 + x86_64 merged via
`lipo`), then:

```bash
tar -xzf sinequanon-macos-universal.tar.gz && xattr -d com.apple.quarantine sinequanon 2>/dev/null; ./sinequanon
```

### From source

```bash
cargo build --release     # ~8 min; then target/release/sinequanon
cargo test                # 44 tests
```

## Usage

```bash
sinequanon                          # graphical interface
sinequanon --lang en                # graphical interface in English
sinequanon export -f "sin(x)" -f "x^2/4-2" --svg curve.svg
sinequanon export -p "2+cos(theta)" --png curve.png --px-par-mm 6
sinequanon export -c "cos(t);sin(t)/2" --t-min -6.28 --t-max 6.28
sinequanon export -f "log(x)" --log-x --png log.png
sinequanon export -f "x^2" --aire 0:0:2 --tangente 0:2 --point 0:1 --svg tp.svg
sinequanon --aide
```

- `--point C:x`: point on curve #`C` at abscissa `x` (or at parameter
  `t`/`θ` for parametric/polar curves);
- `--tangente C:x`: tangent to function #`C` at `x`;
- `--aire C:a:b`: hatched integral of function #`C` between `a` and `b`.

(Options are French for historical parity with the original software;
`aire` = *area*, `tangente` = *tangent*, `point` = *point*.)

Expression syntax: `+ - * / ^`, functions `sin cos tan asin acos atan
atan2 sinh cosh tanh exp ln log log2 sqrt abs floor ceil round sign min max
mod pow`, constants `pi` (or `π`) and `e`, variables `x` (function), `t`
(parametric), `theta` (or `θ`, polar). Implicit multiplication accepted.

## Continuous integration (GitHub Actions)

The workflow [`.github/workflows/build.yml`](.github/workflows/build.yml):

1. **tests** — `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` on every push to `main`;
2. **builds** — on `v*` tags or manual dispatch (`workflow_dispatch`):
   - Windows `x86_64-pc-windows-msvc` → **`sinequanon-windows-x86_64.exe`**,
   - macOS arm64 + x86_64 → **`sinequanon-macos-universal.tar.gz`** (via `lipo`),
   - Linux `x86_64` **gnu** (GUI) and **static musl** (CLI), `aarch64` gnu and musl (via `cross`, non-blocking);
3. **release** — on `v*` tags: GitHub Release publication with all files
   + `SHA256SUMS`.

```bash
gh workflow run build                 # manual build
git tag v0.2.0 && git push --tags     # automatic build + release
```

## Architecture

- **100% Rust** (`#![forbid(unsafe_code)]`): [egui/eframe](https://github.com/emilk/egui) interface,
  expression parser/evaluator, adaptive sampling, Liang-Barsky clipping,
  PNG encoder (stored-deflate blocks) and SVG generator all written from
  scratch — zero compiled C dependencies.
- `src/expr.rs` parser/evaluator · `src/grid.rs` mm axes ·
  `src/curve.rs` curves + line styles · `src/annot.rs` points/tangents/
  integrals (central derivative, trapezoids, hatching) · `src/tableau.rs`
  sign/variation tables (original grammar) · `src/tabgen.rs` generator
  from a curve · `src/render.rs` SVG/PNG ·
  `src/png.rs` raster + encoder + 5×7 bitmap font · `src/i18n.rs` bilingual
  strings · `src/app.rs` interface · `src/session.rs` JSON session.

## v1.4 status — Calculs: value tables and integration (man. p. 96-99)

| Included | Details |
|---|---|
| Value table | Calculs menu; automatic mode (first value + step) or manual (constant expressions accepted: "3/4", "pi", "sqrt(2)"); one-row scroll with ◀▶; 10 rows shown as in the original |
| Fractions | checkbox: rational values display as fractions (denominator ≤ 24), otherwise decimals truncated to 6 |
| Target curves | functions (x, y) and parametric curves (t, x, y); polars are rejected, as in the original |
| Copy | "Copy" button: tab-separated table to the clipboard (headers + values) |
| Drawing | checkbox: the table is drawn on the sheet (opaque background, bold title, italic headers), editable mm position; exported in every format (SVG, PNG, BMP, GIF, EPS, PDF), placed after simulations, before the diagram |
| Integration | Calculs menu; rectangles (left, right, midpoints) or trapezoids, n subdivisions (1..500), approximate value + lower/upper bounds; the window reuses the visible frame range |
| Session | the interface autosave now restores the WHOLE state (2-variable series, trees, simulations, diagram and tables, which were lost since v1.0) |
| Note | the hatched area display under a curve already exists via "Annotations/Integrals" (graphical module); numeric integration completes the menu with the value + bounds |

## v1.5 status — Diagram: geometric objects (man. p. 30-41)

The Diagram is almost complete: every object of the menu is ported as
the second milestone (conics and "mathematical" texts come in v1.6).

| Included | Details |
|---|---|
| Segment | by two points; median or altitude of a triangle (foot by projection, as in the original); bare/arrow/dot endpoints; solid or dotted line |
| Vector | named start + named end, or free components (u ; v); optional italic name |
| Line | 7 constructions (man. p. 31-32): point + direction (two points or vector), point + normal vector, parallel / perpendicular to a named line, perpendicular bisector, angle bisector (3 points, the 2nd is the vertex); clipped to the page edges, solid or dotted |
| Ray | named origin + direction: named point, vector (u ; v) or polar angle in ° |
| Circle | center + radius, center + circle point, two diametral points; optional fill |
| Ellipse | center + semi-axes, or rectangle through two opposite corners; optional fill |
| Polygons | arbitrary vertices, regular n-gon on an edge, parallelogram (A · B · C), 9 predefined shapes on an edge (isosceles, equilateral, right-angled at A, square, rectangle, rhombus, pentagon, hexagon, octagon) with editable h; optional vertex crosses; optional fill |
| Angle | angle mark with 16-segment arc, always the shortest sweep; automatic radius (half the shortest leg) or forced |
| Area | list of named vertices filled with a light colour (background of the drawing) |
| Text | ordinary text placed at (x, y): bold, italic, vertical, size and colour |
| Drawing order | areas first, then objects in list order, then texts on top (man. p. 40) |
| Interface | 10 new buttons in the Diagram toolbar; generic edit window (point names typed on the keyboard, spinner values, combo boxes); drop-down lists of existing points are not ported (keyboard input, like the rest of the base) |
| Fixes | raster fill of open polygons (the closing edge was missing since v0.4, revealed by areas); PDF, SVG, PNG, BMP, GIF and EPS all render the diagram |


## v1.6 status — Conics, mathematical texts, inequalities, protractor

The fourth family of curves (man. p. 19-24) and the last Diagram objects
(conics man. p. 35-37, inequalities p. 80, protractor p. 87-88) are
ported, along with a preview fix that dates back to v1.3.

| Included | Details |
|---|---|
| Mathematical text | LaTeX expressions placed at (x, y): \frac{…}{…}, \sqrt{…}, subscripts and superscripts, \pi and Greek letters (α β γ δ ε λ μ ρ σ τ φ Φ ω Σ Δ), colours \blue \red \green \black; rendered in every export |
| Conic | focus + directrix + eccentricity definition (e < 1 → ellipse, e = 1 → parabola, e > 1 → hyperbola) or Cartesian equation ax² + bxy + cy² + dx + ey + f = 0; optional tracing of: centre, focal point(s), directrix(es), axis(es), vertex/vertices, asymptote(s) (man. p. 35-37) |
| Derivative / antiderivative | two new curve natures: f′ via symmetric differences, antiderivative F via composite Simpson with F(x₀) = y₀, both driven by an expression entered in full (man. p. 19) |
| Line from reduced equation | eighth construction: y = m·x + p entered directly; labels of Diagram objects are clamped inside the page |
| Curve point by point | list of points (x, y; optional slope in degrees), up to 20, smoothing 0..200; with slopes: Bézier arcs (Hermite), without: Catmull-Rom; closed when the last point equals the first; value lookup and value tables supported (man. p. 22-24) |
| Inequalities | system of at most 10 linear constraints a·x + b·y + c ≥ 0 or ≤ 0 (strict or not); the solution area OR its complement is hatched at 45°, adjustable spacing (3 mm default); intersection computed in sheet coordinates (Sutherland–Hodgman clipping) (man. p. 80) |
| Protractor | centre in page mm and radius in true mm (40 to 100, independent of the coordinate system); high-school type: trigonometric counterclockwise graduations in degrees and radians (notable angles); middle-school type: clockwise graduations from 0 at the west like a ruler, full circle or half circle sitting on its baseline; inner grid; "simple unit circle" mode (no graduation marks); "notable values" = dashed rays at multiples of 30°/45° (simplified take on the original option) (man. p. 87-88) |
| Interface | 13th Diagram button (protractor); dedicated edit windows for mathematical texts, conics and the protractor |
| GUI preview | fix for a gap dating back to v1.3: the Diagram is now drawn in the on-screen preview (previously it appeared only in exports) |
| Vertical texts | bitmap raster aligned for good: vertical text = −90° rotation (read bottom-up), identical to the SVG and the manual's "⁄" angle |
| Not ported | mouse drag of Diagram objects (every object, including the protractor, is placed by coordinates); radian labels at non-notable multiples of 15° |


## v1.7 status — Family of functions fp(x)

The fifth family of curves (man. p. 26-27) is ported: an expression
depending on the parameter `p` (the parameter name is necessarily p) draws
as many curves as there are values of p.

| Included | Details |
|---|---|
| Family fp(x) | expression in `x` and `p`, implicit multiplication accepted (manual examples: `px^2 - 3px + 5`, `p sin x`, `(p/2)x^2 + log p`); parameter interval and step: [−5, 5] step 1 by default, i.e. 11 curves; swapped bounds accepted, 256 curves maximum (man. p. 26) |
| Palette | a different colour for each value of p, "chosen by the computer": hues spread by the golden angle, S 75%, V 85% (simplified take on the original) |
| p labels | value of p placed on its own curve at a chosen display abscissa (expression in p alone, "1" by default); position above / on the curve / below; colour of the curve (or of its palette hue); height 2.6 mm; label omitted when the abscissa is out of range |
| GUI preview | "progression" options: progressive drawing curve by curve (90 ms) or detailed by slices of points (25 ms), restarted on any change to the curve; labels appear only at the end; GUI-only options — exports always draw the complete family |
| CLI | `-F/--famille EXPR` with `--p-min/--p-max/--p-pas`, `--fam-palette`, `--fam-valeurs`, `--fam-x`, `--fam-pos dessus|sur|dessous` |
| Outputs | SVG, PNG, BMP, GIF, EPS and PDF (via rasterisation), per-curve colours and labels included |
| Not applicable | diagram point / tangent / integral on a family (several y per x); value table (explicit error) |


## v1.9 status — named functions f1..f10 and composition (man. p. 18)

Expressions can now call user-defined functions and compose them, as in
the original.

| Included | Details |
|---|---|
| References | `f1`..`f10` in any expression (functions, derivatives, primitives, value tables, calculations); `fK` alone means `fK(x)` |
| Definition order | function fN may only use the functions before it in the list — neither itself nor a later function (man. p. 18); other kinds (derivative, primitive, parametric, polar, family) see all defined functions |
| Composition | `f1of2(x)` = f1(f2(x)), with lowercase `o`, uppercase `O` or `°`; chains `f1of2of3`; `f4(f2(x))` equals `f4of2(x)` (manual examples) |
| Substitution | the argument replaces x in the definition, even when compound: `f1(2x+1)`; resolution happens at evaluation time, so editing f1 updates f3 automatically |
| Numbering | fN = Nth curve of kind "function" in the list (the first ten are referenceable); the list and selectors show `f1 : y = …` |
| Tests | 220 tests, including the manual's f3/f4/f5/f6 examples, glued/spaced/`°` composition, explicit argument, rejected self-reference, value table and annotations |
| Not ported | decimal comma (the point remains mandatory, the comma separates arguments) |


## v1.10 status — particular points on a curve (man. p. 82-83)

Up to 10 particular points per function or parametric curve, with a
name, font, position, colour, dimension lines, tangent, normal and
tangent double arrow.

| Included | Details |
|---|---|
| Point | abscissa (or parameter t) as a number or a **calculated constant** (`pi/2`, `sqrt(2)`); up to 10 points per curve (button disabled and curve change refused beyond that) |
| Name | at most 3 characters, one of 8 positions around the point + centre (name hidden); default top right; Times / Arial / Courier font (generic families, approximation of the Windows fonts), size in mm, bold, italic, **own colour** |
| Strokes | colour chosen from the dialogue's **16 colours**; **dimension lines** dashed to both axes (ticked by default), **tangent** and **normal** drawn across the whole page (normal perpendicular in mathematical coordinates, hence visually wrong in a non-orthonormal frame, as in the manual), **tangent double arrow** dashed with solid heads (20 mm, for extrema) |
| Compatibility | old `--point` points and earlier sessions keep their marker and coordinates (no `style` field); new points draw no marker |
| CLI | `--point-options C:x:name:position:colour:options` (position top-left…bottom-right, colour RRGGBB, options cote+tangente+normale+fleche); `--session` now also reloads points, tangents and integrals |
| Interface | "Point characteristics" window: curve, calculated abscissa, name, font, 3×3 position grid, 16 colours, 4 checkboxes; session saved with the abscissa expression |
| Tests | 228 tests, including dimension lines/tangent/normal in a non-orthonormal frame, double arrow, 3-character name and positions, compatible serialisation, SVG and PNG |
| Not ported | installed Windows fonts (three generic families), decimal comma |


## v1.8 status — expression engine: the manual's full syntax (p. 16-19)

Function entry now follows the complete syntax described in the manual:
the 9 operators and 21 functions, bracket-free application, real
factorial, fractional powers and domains of definition.

| Included | Details |
|---|---|
| Function list | the manual's 21 functions (p. 17): abs, arccos, arcsin, arctan (asin/acos/atan aliases still accepted), argch, argsh, argth, carré/carre, ch, cos, exp, frac, int, ln, log (decimal), racine, sh, sin, tan, th; case-insensitive; `pi` and `e` recognised |
| Bracket-free application | "2 sin x", "p sin x", "log p" (man. p. 16 and 26): the argument is the next primary factor — functions bind tighter than `^` (p. 17), so `sin x^2` = (sin x)²; two-argument functions (min, max, mod, pow, atan2) keep their brackets |
| Relational operators | `<`, `>`, `<=`, `>=` (and `≤`, `≥`) at the lowest precedence: a comparison evaluates to 1 when true, NaN otherwise — the curve is not drawn outside the interval: `(3/(x-1))(x>=2)`, `(3/(x-1))(x>1)(x<=5)` (man. p. 19) |
| Factorial | postfix `x!`: exact for integers, real values through Γ(x+1) (Lanczos g = 7), poles at negative integers → not drawn; `1.5!` ≈ 1.3293; function-application precedence: `-3!` = −6, `3!^2` = 36, `2^3!` = 64; the manual's example `6/(x!(3-x)!)` passes through (0, 1), (1, 3), (2, 3), (3, 1) |
| Fractional powers | `x^y` is real for x < 0 when y = p/q with q odd: `x^(1/3)` is drawn over all of ℝ, as is `x^(2/3)`; sign follows the parity of p; even denominator (`x^(1/2)`) → out of domain (man. p. 18) |
| Precedence | brackets; implicit multiplication (`3x+4` = (3*x)+4, `3x^4` = 3*(x^4)); functions; unary minus; `^` (right-associative); `*` `/`; `+` `-`; relational (man. p. 17) |
| Tests | 213 tests, including: factorial and Γ (poles included), odd/even-denominator powers, domains of definition, bracket-free application, manual aliases |
| Not ported | decimal comma (the point remains mandatory, the comma separates arguments) |


## Roadmap (option-by-option parity with the original 2.9.4)

- ✅ v0.1 — plotting core: curves, axes, 5 × 5 mm grid, SVG/PNG, session
- ✅ v0.2 — graphical module: points, tangents, hatched integrals + bilingual interface
- ✅ v0.3 — sign and variation tables (original's text code) + generation from a curve
- ✅ v0.4 — statistics (module v0.4): data series at one variable (histogram
  of classes, cumulative frequency polygon, box plot, bar chart, Henry line) —
  rendering compared against the manual's figures
- ✅ v0.5 — probability (module v0.5): probability laws (normal, binomial,
  Poisson, exponential) + rendering (style "Probability law")
- ✅ v0.6 — numeric sequences (module v0.6): explicit sequences `u_n = f(n)`
  (staircase) and recurrence sequences `u_{n+1} = f(u_n)` (spider web)
- ✅ v0.7 — sequences v2: full parity (variable `x`, first index n₀,
  first term u₀, true spider web in the coordinate system, GUI editor)
- ✅ v0.8 — 2-variable statistics (module v0.8): scatter plots, 8 regressions
  (weighted least squares, Mayer, polynomials *), y/x roles, covariance,
  correlation + corrected correlation
## v1.3 status — Diagram (base), preferences and PDF printing (man. p. 89-102, 27-44)

First milestone of the Diagram module: named points and Bézier curves,
plus default settings and printing.

| Included | Details |
|---|---|
| Diagram points | name + (x, y), cross + italic name on the sheet; entered in the "Diagram point" window (the original's mouse drag is not ported) |
| Bézier curves | 4 named control points, tangents (AB) at A and (CD) at D, 80 Bernstein samples; missing points draw nothing (as in the original, points exist before the curve) |
| Preferences | frame + page-layout settings window, saved to `Preferences_sqn.txt` (home folder) in the exact manual p. 90 format (`Orientation:Portrait`, French decimals accepted…) ; the "New drawing" button applies the preferences page |
| Printing | A4 PDF 1.4 export: raster placed at 1:1 scale (1 mm = 2.8346 pt) under the left/top margins of the preferences, portrait/landscape — "PDF (sinequanon.pdf)" button + CLI option `--pdf` |
| Not ported | the rest of the Diagram: segments/vectors/lines/circles/ellipses/polygons/angles/shaded areas/conics, texts/LaTeX; mouse drag; preference colours/fonts are kept in the file but not wired to the rendering |

## v1.1 status — Calculs: equation solver + extrema (solve module)

The « Calculs » menu (solving part, manual p. 95-96) is ported:
numerical equation solving and local extrema.

| Included | Details |
|---|---|
| Solver | sweep + dichotomy (80 iterations, ≈1e-12 relative precision) |
| Equations | f(x) = g(x) between two of the 10 functions, or f(x) = 0 (zeros) |
| Extrema | numeric-derivative zeros (central differences), nature from the second derivative (minimum / maximum) |
| Values | displayed in the « Résoudre une équation… » window (x ≈ …, y ≈ …) |
| Sheet | « mark the points on the sheet » option: solutions / extrema become point annotations (persisted in the session) — the original's « graphical interpretation » |
| Interval | draggable bounds, initialised from the page's visible range |

## v1.2 status — graphics: BMP, GIF and EPS (man. p. 99-101)

The original's graphics sub-menu offers BMP/GIF/EPS beyond SVG: all
three are ported, sharing the PNG raster.

| Included | Details |
|---|---|
| BMP | Windows 24-bit (BGR, bottom-up rows, 32-bit padding) — raster identical to PNG byte-for-byte |
| GIF | GIF89a 256 colours: 6-6-6 web palette (216) + 32 greys, standard LZW compression (9-12 bit codes, CLEAR/END) — local quantization within 51 per channel |
| EPS | Level-2 EPS with the full raster embedded (ASCIIHexDecode, scaled unit square, ImageMatrix [w 0 0 -h 0 h]) — imports directly in LaTeX through \includegraphics |
| Interface | BMP/GIF/EPS buttons in the export section + CLI options --bmp/--gif/--eps |
| Not ported | JPG, EMF/WMF (Windows binary formats); the original EPS is a level-2 PostScript — the complete image is embedded here (note: no vector path) |

## v1.0 status — statistical simulations (simu module)

The simulations module (manual p. 65–74) is ported: 7 models,
4 chart types, automatic scaling, theoretical curves and fluctuation.

| Included | Details |
|---|---|
| Models | discrete uniform [min;max], continuous uniform, Bernoulli (p), binomial B(n;p), geometric (first success), Poisson (λ), normal (μ;σ) |
| Generator | dependency-free xorshift64* (no `rand`): seed 0 = neutral seed, draws are replayed bit-exact at export time |
| Size / count | up to 1,000 samples of 10,000 draws (panel bounds) |
| Charts | points (mean fluctuation), histograms (one band per sample), pooled histogram, box plots (one per sample) |
| Discrete bars | one bar per value for discrete laws (die: 6 bars, Bernoulli: 2 bars); class spread applies to continuous laws only (man. p. 67–68) |
| Theoretical | mean line (points), theoretical count (histograms, 50/6 for a die), density curve (pooled) |
| Fluctuation | mean ± 1.96 √(p(1−p)/n) at 95% (Bernoulli only, man. p. 71) |
| Auto scale | the « Lancer » button re-seeds (clock) and fits both axes from the chart's range |
| Panel | pooled grid: count, mean, standard deviation, min, max over all draws |

- ✅ v0.9 — probability trees (module v0.9): code/name/probability grid
  (& prefix = bar), levels of equal width + evenly spread terminals,
  Ω at the root, « no grid »
- ✅ v1.0 — statistical simulations (simu module): 7 probability models,
  4 charts (points / histograms / pooled histogram / boxes), one bar per
  value for discrete laws, automatic scaling, theoretical curve, mean
  fluctuation at 95%, seed-replayed identical draws
  (The original « Séries ordonnées » checkbox only sorts the on-screen
  data grid — no exported rendering — and is not ported.)
- ✅ v1.1 — Calculs: approximate equation solving (f = g or f = 0,
  dichotomy) + automatic local extrema, points marked on the sheet
  (The value tables and the rectangle / trapezoid integration methods
  of the Calculs menu (man. p. 96-99) are still to be ported.)
- ✅ v1.4 — value tables (auto/manual, fractions, copy, drawing) +
  numeric integration (4 methods, bounds) in the Calculs menu
- ✅ v1.2 — BMP 24-bit, GIF 256-colour (LZW) and level-2 EPS exports
  (embedded ASCIIHex image — not vector; JPG and EMF/WMF not ported)
- ✅ v1.3 — Diagram base (named points + Bézier), Preferences
  (`Preferences_sqn.txt`, manual format), A4 PDF printing (`--pdf`)
- ✅ v1.5 — Diagram objects: segments (median/altitude), vectors,
  lines (7 constructions), rays, circles, ellipses, polygons (9
  predefined, regular, parallelogram), angles, areas, ordinary texts;
  areas first, objects in list order, texts on top (man. p. 40);
  raster fill fix
- ✅ v1.6 — conics, mathematical texts (LaTeX), derivative/antiderivative,
  line from reduced equation, curve defined point by point, inequalities
  (hatching), angle protractor (mouse drag of Diagram objects remains
  not ported)
- ✅ v1.7 — family of functions fp(x): parameter p ([−5, 5] step 1 by
  default, 256 curves max), "chosen by the computer" palette, p value
  labels (display abscissa, above/on/below), curve-by-curve progression
  in the GUI preview (point annotations and value tables do not apply
  to a family)
- ✅ v1.8 — expression engine: the manual's 21 functions
  (arccos/arcsin/arctan, argsh/argch/argth, sh/ch/th, int, frac, carré,
  racine…), bracket-free application ("2 sin x", "log p"), relational
  operators and domains, real factorial Γ(x+1), x^(p/q) powers with odd
  denominator over all of ℝ
- ✅ v1.9 — named functions f1..f10: references in any expression
  (`fK` alone = `fK(x)`), earlier-function restriction, composition
  `f1of2` / `f1°f2` / `f1(f2(x))`, argument substitution, numbering
  shown in the list and selectors (man. p. 18)
- ✅ v1.10 — particular points on a curve: name (3 chars) and font,
  8 positions around the point (centre = hidden name), 16 colours,
  dashed dimension lines to the axes, tangent, normal, tangent double
  arrow, calculated abscissa, 10 points per curve (man. p. 82-83)

## Credits and license

- Rust code: independent project under the **MIT** license ([LICENSE](LICENSE)).
- Credit for the concept: **Patrice Rabiller** and **Patrick Pradeau** for
  [Sine qua non](http://www.patrice-rabiller.fr/SineQuaNon/menusqn.htm)
  (freeware, Delphi sources published in 2010). Thanks to them for the idea,
  the implicit specification and the 5 × 5 mm grid.
