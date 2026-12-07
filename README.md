# Sine qua non (Rust)

Réécriture **indépendante et intégrale en Rust** du cœur du traceur de courbes
**Sine qua non** — logiciel français historique (Delphi) créé par
**Patrice Rabiller** en 2004, co-écrit par **Patrick Pradeau** depuis 2010,
destiné aux professeurs de mathématiques et à leurs élèves.

> Ce dépôt n'est pas le projet original : c'est un nouveau programme écrit
> à partir de zéro (aucune ligne de code Delphi réutilisée). Le Sine qua non
> original reste téléchargeable sur le
> [site de Patrice Rabiller](http://www.patrice-rabiller.fr/SineQuaNon/menusqn.htm).

**README en anglais : [README.en.md](README.en.md)**

![Exemple](docs/exemple.png)

## État v0.4 — statistiques : série à une variable (module v0.4)

Le module **statistiques** (données à une variable) est porté, avec le
rendu repassé en option sur les captures des figures du manuel v2.9.4
(histogramme, polygone des effectifs, boîte à moustaches, diagramme en
bâtons, droite de Henry).

| Inclus | Détail |
|---|---|
| Série | histogramme en classes (aire ∝ effectif), polygone des effectifs cumulées, boîte à moustaches (± quartiles/déciles), diagramme en bâtons, droite de Henry (loi de probabilité) |
| Rendu | légende « 🟩 = 1,0 % », grille **pointillée** de petits carreaux 5 × 5 mm, chiffres d'axes gris, ticks qui traversent l'axe, chutes aux quartiles, valeurs numérotées français |
| Interface | fenêtre « Statistiques à une variable » bilingue FR/EN, panneau Calculs (n°, Total) |

**Pas encore inclus** (feuille de route, une release par module) :
arbres pondérés, suites, extrema/zéros, expressions LaTeX, export
BMP/GIF/EMF/EPS, courbes de Bézier, impression, préférences globales.

## État v0.5 — probabilités : lois de probabilité (module v0.5)

Le module **probabilités** est porté : les lois de probabilité (normale,
binomiale, Poisson, exponentielle) se modélisent par leurs fonctions de
densité (pdf) et de distribution (cdf), et le style « Loi de probabilité »
trace la densité sur l'axe des valeurs (loi par défaut : normale ajustée
sur les données, comme la droite de Henry).

| Inclus | Détail |
|---|---|
| Lois | normale (μ, σ), binomiale (n, p), Poisson (λ), exponentielle (λ) — pdf/cdf, P(X = k) |
| Rendu | courbe de densité normalisée au pic + légende « Loi … : μ = …, σ = … » |
| Interface | style « Loi de probabilité » (fenêtre Statistiques), panneau Calculs |

## État v0.9 — arbres de probabilités (module v0.9)

Le module arbres pondérés (manuel p. 62–64) est porté : grille
code / nom / probabilité, niveaux à largeur égale, terminaux répartis
à hauteur égale, Ω au pied, « sans grille ».

| Inclus | Détail |
|---|---|
| Données | liste de branches `BrancheArbre { code, nom, proba }` (code 3× = 1ᵉʳ niveau, 32 = 2ᵉ branche issue de 3, 341 = 1ʳᵉ issue de 34…) |
| Noms | texte libre ; préfixe `&` = barre horizontale au-dessus du nom (Ā) |
| Probabilités | nombre décimal ou texte quelconque (0,5 ; p ; 1 p) |
| Layout | niveaux à largeur égale sur la page, terminaux triés alphabétiquement, hauteur répartie également, parents = moyenne des filles, pied = moyenne du niveau 1 |
| Options | Ω (univers des possibles), « effacer la grille et les axes » (cochée par défaut = fond opaque pleine page), couleur, épaisseur |
| Interface | section « Arbres de probabilités » du panneau latéral + éditeur (grille code/nom/proba, exemple du manuel, aperçu niveaux/feuilles) |

## État v0.8 — statistiques à 2 variables (module v0.8)

Le module nuage de points / régressions (manuel p. 52–54) est porté :
table des couples (xᵢ, yᵢ, nᵢ), 8 natures d'ajustement, rôle des
variables et calculs (covariance, corrélation, corrélation corrigée).

| Inclus | Détail |
|---|---|
| Données | couples pondérés (xᵢ, yᵢ, nᵢ — effectif 1 par défaut) |
| Régressions | linéaire, logarithmique, exponentielle, puissance, Mayer (k préréglable), polynômes degré 2–4, « aucune courbe » |
| Variable | rôles y = f(x) / x = f(y) |
| Calculs | moments pondérés (x̄, ȳ, σx, σy), covariance, r linéaire, r corrigé selon la nature |
| Rendu | nuage (disques rouges, repère de la page) + courbe colorée + équation à la française en légende |
| Interface | section « Séries 2 var. » du panneau latéral + éditeur complet |

## État v0.7 — suites numériques à parité complète (module v0.7)

Le module **suites numériques** complète la parité avec l'original
(manuel p. 75–76) : les suites de la forme `u_n = f(n)` (escalier) et
les suites par récurrence `u_{n+1} = f(u_n)` (toile d'araignée) sont
saisies **avec la variable x** comme dans l'original, avec premier indice
et premier terme réglables.

| Inclus | Détail |
|---|---|
| Suites | `u_n = f(n)` (explicite) et `u_{n+1} = f(u_n)` (récurrence) |
| Variables | `x` (syntaxe d'origine) ; `n`/`u` de la v0.6 restent acceptés |
| Réglages | premier indice n₀ et premier terme u₀ (défaut 0, comme l'original) |
| Rendu | escalier (explicite) ; toile d'araignée : diagonale `y = x`, courbe `y = f(x)`, cobweb — dans le repère de la page |
| Interface | section « Suites » du panneau latéral : ajouter, éditer, masquer, supprimer |

## État v0.3 — tableaux de signes et de variations

| Inclus | Détail |
|---|---|
| Courbes | fonctions `y = f(x)`, courbes paramétrées, courbes polaires |
| Repère | origine quelconque, unité en mm, échelles linéaire **ou logarithmique** |
| Grille | petits carreaux **5 × 5 mm** comme l'original, page jusqu'au format A0 |
| Points | placés sur n'importe quelle courbe (fonction, paramétrée, polaire) avec coordonnées affichées |
| Tangentes | en un point d'une fonction — dérivée numérique (différences centrées), équation `y = mx + p` affichée |
| Intégrales | aires **hachurées** entre la courbe et l'axe des abscisses, valeur `∫ ≈` (trapèzes) |
| **Tableaux** | **code texte fidèle à l'original** : cases `[a:b:c]`, séparateurs `|` `||` `|0` `0`, repli barre simple, flèches `/:>` `\:>` `_>`, hachures `//`, macros `\infty` `\sqrt{}` `\frac{a}{b}` `\array{}` `\text{}` `\left|` — rendu avec barres **par rangée**, zéros **sur** les barres, valeurs **centrées sur** les frontières, flèches étirées avec garde ; 10 exemples de l'original inclus (`Var1…Var8`, `Sgn`, `Abs`) |
| **Générateur** | **« ⚡ Depuis une courbe »** : zéros de f′ par balayage + bissection, signes, valeurs de f aux points critiques et aux bornes, flèches — code généré **éditable** dans la fenêtre du tableau |
| Interface | graphique (egui), **bilingue français / anglais** (sélecteur, persisté), molette = zoom, glisser = déplacer, session auto-sauvegardée (courbes + langue + annotations **+ tableaux**) |
| Export | **SVG** (mm, imprimable 1:1, labels et hachures vectoriels) et **PNG** (hachures, marqueurs, texte bitmap) — tableaux inclus |
| Analyse | syntaxe calculatrice, multiplication implicite (`2x`, `3sin(x)`), coupure aux asymptotes |

**Pas encore inclus** (feuille de route, une release par module) :
lois de probabilité (binomiale, normale), arbres pondérés,
suites, extrema/zéros, expressions LaTeX, export BMP/GIF/EMF/EPS,
courbes de Bézier, impression, préférences globales.

## Installation

### Linux — toute distribution (une ligne)

```bash
curl -fsSL https://raw.githubusercontent.com/devfrp/sinequanon/main/install.sh | bash
```

- Priorité au build **gnu** (liaison glibc dynamique) : l'interface graphique
  fonctionne (wayland/GL chargés dynamiquement) ; binaire **musl statique**
  en secours et option `--static` pour serveurs/conteneurs (CLI seulement —
  un binaire 100 % statique ne peut pas charger les bibliothèques graphiques).
- Somme SHA-256 vérifiée automatiquement ; installation dans `/usr/local/bin`
  (ou `~/.local/bin` sans droits root).
- Dépôt **public** : aucun token requis. Sur un miroir privé, ajoutez
  `GITHUB_TOKEN=…` avant le `curl` (ou connectez `gh auth login`).
- Alternatives : `curl … | bash -s -- --bin-dir ~/bin`, `--version v0.2.0`
  ou `--static`.

> Si le CDN de `raw.githubusercontent.com` vous sert un script périmé
> (rare mais vu), contournez-le :
> `curl -fsSL -H "Accept: application/vnd.github.raw" https://api.github.com/repos/devfrp/sinequanon/contents/install.sh | bash`

### Windows — `.exe`

Téléchargez `sinequanon-windows-x86_64.exe` sur la page
[Releases](https://github.com/devfrp/sinequanon/releases) (build MSVC
automatique par GitHub Actions).

### macOS — binaire universel

Téléchargez `sinequanon-macos-universal.tar.gz` (arm64 + x86_64 fusionnés par
`lipo`), puis :

```bash
tar -xzf sinequanon-macos-universal.tar.gz && xattr -d com.apple.quarantine sinequanon 2>/dev/null; ./sinequanon
```

### Depuis les sources

```bash
cargo build --release     # ~8 min ; puis target/release/sinequanon
cargo test                # 44 tests
```

## Utilisation

```bash
sinequanon                          # interface graphique
sinequanon --lang en                # interface graphique en anglais
sinequanon export -f "sin(x)" -f "x^2/4-2" --svg courbe.svg
sinequanon export -p "2+cos(theta)" --png courbe.png --px-par-mm 6
sinequanon export -c "cos(t);sin(t)/2" --t-min -6.28 --t-max 6.28
sinequanon export -f "log(x)" --log-x --png log.png
sinequanon export -f "x^2" --aire 0:0:2 --tangente 0:2 --point 0:1 --svg tp.svg
sinequanon --aide
```

- `--point C:x` : point sur la courbe n° `C` à l'abscisse `x` (ou au
  paramètre `t`/`θ` pour les courbes paramétrées/polaires) ;
- `--tangente C:x` : tangente à la fonction n° `C` en `x` ;
- `--aire C:a:b` : intégrale hachurée de la fonction n° `C` entre `a` et `b`.

Syntaxe des expressions : `+ - * / ^`, fonctions `sin cos tan asin acos atan
atan2 sinh cosh tanh exp ln log log2 sqrt abs floor ceil round sign min max
mod pow`, constantes `pi` (ou `π`) et `e`, variables `x` (fonction), `t`
(paramétrique), `theta` (ou `θ`, polaire). Multiplication implicite acceptée.

## Intégration continue (GitHub Actions)

Le workflow [`.github/workflows/build.yml`](.github/workflows/build.yml) :

1. **tests** — `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` à chaque push sur `main` ;
2. **builds** — sur tag `v*` ou déclenchement manuel (`workflow_dispatch`) :
   - Windows `x86_64-pc-windows-msvc` → **`sinequanon-windows-x86_64.exe`**,
   - macOS arm64 + x86_64 → **`sinequanon-macos-universal.tar.gz`** (via `lipo`),
   - Linux `x86_64` **gnu** (GUI) et **musl statique** (CLI), `aarch64` gnu et musl (via `cross`, non bloquant) ;
3. **release** — sur tag `v*` : publication GitHub Release avec tous les
   fichiers + `SHA256SUMS`.

```bash
gh workflow run build                 # build manuel
git tag v0.2.0 && git push --tags     # build + release automatiques
```

## Architecture

- **100 % Rust** (`#![forbid(unsafe_code)]`) : interface [egui/eframe](https://github.com/emilk/egui),
  parser/évaluateur d'expressions, échantillonnage adaptatif, découpe
  Liang-Barsky, encodeur PNG (blocs deflate « stored ») et générateur SVG
  écrits maison — zéro dépendance C compilée.
- `src/expr.rs` analyseur/évaluateur · `src/grid.rs` repère mm ·
  `src/curve.rs` courbes + styles de trait · `src/annot.rs` points/tangentes/
  intégrales (dérivée centrée, trapèzes, hachures) · `src/tableau.rs`
  tableaux de signes/variations (grammaire de l'original) · `src/tabgen.rs`
  générateur depuis une courbe · `src/render.rs` SVG/PNG ·
  `src/png.rs` raster + encodeur + police bitmap 5×7 · `src/i18n.rs`
  bilinguisme · `src/app.rs` interface · `src/session.rs` sauvegarde JSON.

## État v1.0 — simulations statistiques (module simu)

Le module simulations (manuel p. 65–74) est porté : 7 modèles,
4 graphiques, échelle automatique, cours théorique et fluctuation.

| Inclus | Détail |
|---|---|
| Modèles | uniforme discrète [min;max], uniforme continue, Bernoulli (p), binomiale B(n;p), géométrique (1ᵉʳ succès), Poisson (λ), normale (μ;σ) |
| Générateur | xorshift64* sans dépendance (sans `rand`) ; graine « 0 » = graine neutre : les tirages sont rejoués à l'identique à l'export |
| Taille / nombre | jusqu'à 1 000 × 10 000 ajustements (bornes du panneau) |
| Graphiques | points (fluctuation des moyennes), histogrammes (une bande par échantillon), histogramme de l'ensemble, boîtes à moustaches (une par échantillon) |
| Barres discrètes | une barre par valeur pour les lois discrètes (dé : 6 barres, Bernoulli : 2 barres) ; la répartition en classes ne s'applique qu'aux lois continues (man. p. 67–68) |
| Théorique | ligne de la moyenne (points), effectif théorique (histogrammes, 50/6 pour un dé), courbe de densité (ensemble) |
| Fluctuation | mean +/- 1,96 √(p(1−p)/n) à 95 % (Bernoulli uniquement, man. p. 71) |
| Échelle auto | le bouton « Lancer » resème (horloge) et règle l'échelle des 2 axes du repère depuis la plage du graphique |
| Panneau | grille générale : effectif, moyenne, écart type, min, max sur l'ensemble des tirages |

## État v1.1 — calculs : solveur + extrema (module solve)

Le menu « Calculs » (partie résolution, man. p. 95-96) est porté :
résolution approchée d'équations et extrema locaux.

| Inclus | Détail |
|---|---|
| Solveur | balayage (1 échantillon ≈ tous les 2,5 ‰ de l'intervalle) + dichotomie (80 itérations, précision ≈ 1e-12 relatif) |
| Équations | f(x) = g(x) entre deux des 10 fonctions, ou f(x) = 0 (zéros) |
| Extrema | annulations de la dérivée numérique (différences centrées), nature par dérivée seconde (minimum / maximum) |
| Valeurs | affichées dans la fenêtre « Résoudre une équation… » (x ≈ …, y ≈ …) |
| Feuille | option « marquer les points sur la feuille » : les solutions/extrema deviennent des annotations points (persistées dans la session) — l'« interprétation graphique » de l'original |
| Interval | bornes draggables, initialisées à la plage visible de la page |

## État v1.2 — graphiques : BMP, GIF et EPS (écran p. 99-101)

Le sous-menu graphique de l'original comporte BMP/GIF/EPS en plus de
SVG : les trois sont portés, avec le même raster que le PNG.

| Inclus | Détail |
|---|---|
| BMP | Windows 24 bits (BGR, rangées bas-haut, padding 32 bits) — raster identique au PNG à l'octet près |
| GIF | GIF89a 256 couleurs : palette « web » 6-6-6 (216) + 32 gris, compression LZW standard (codes 9-12 bits, CLEAR/END) — quantification locale ≤ 51 par canal |
| EPS | EPS niveau 2 avec l'image rasterisée intégrée (ASCIIHexDecode, carré unitaire mis à l'échelle, ImageMatrix [w 0 0 -h 0 h]) — importable tel quel dans LaTeX via \includegraphics |
| Interface | boutons BMP/GIF/EPS de la section export + options CLI --bmp/--gif/--eps |
| Non porté | JPG, EMF/WMF (formats binaires Windows) ; l'EPS de l'original est un PostScript niveau 2 — ici l'image complète est intégrée (nota : pas de tracé vectoriel) |

## État v1.3 — Schéma (socle), préférences et impression PDF (man. p. 89-102, 27-44)

Premier jalon du module Schéma : points nommés et courbes de Bézier,
plus les réglages par défaut et l'impression.

| Inclus | Détail |
|---|---|
| Points du schéma | nom + (x, y), croix + nom italique sur la feuille ; saisie dans la fenêtre « Point du schéma » (le déplacement à la souris de l'original n'est pas porté) |
| Courbes de Bézier | 4 points de contrôle nommés, tangentes (AB) en A et (CD) en D, 80 échantillons Bernstein ; points manquants → rien ne se dessine (comme l'original, les points existent avant la courbe) |
| Préférences | fenêtre réglages repère + mise en page, enregistrées dans `Preferences_sqn.txt` (dossier personnel) au format exact du manuel p. 90 (`Orientation :Portrait`, décimales françaises acceptées…) ; le bouton « Nouveau dessin » applique la page des préférences |
| Impression | export PDF A4 1.4 : raster posé à l'échelle 1:1 (1 mm = 2,8346 pt) sous les marges gauche/haute des préférences, orientation portrait/paysage — bouton « PDF (sinequanon.pdf) » + option CLI `--pdf` |
| Non porté | le reste du Schéma : segments, vecteurs, droites, cercles, ellipses, polygones, angles, zones coloriées, coniques, textes/LaTeX ; drag souris des points ; couleurs/polices des préférences sont conservées dans le fichier mais non câblées au rendu |

## État v1.4 — Calculs : table de valeurs et intégration (man. p. 96-99)

| Inclus | Détail |
|---|---|
| Table de valeurs | menu Calculs ; mode automatique (première valeur + pas) ou manuel (expressions constantes acceptées : « 3/4 », « pi », « sqrt(2) ») ; défilement d'une ligne par ◀▶ ; 10 lignes affichées comme l'original |
| Fractions | bouton : les valeurs rationnelles s'affichent en fractions (dénominateur ≤ 24), sinon décimales tronquées à 6 |
| Courbes visées | fonctions (x, y) et courbes paramétrées (t, x, y) ; les polaires sont refusées, comme dans l'original |
| Copie | bouton « Copier » : table tabulée dans le presse-papier (en-têtes + valeurs) |
| Dessin | bouton : la table se dessine sur la feuille (fond opaque, titre gras, en-têtes italiques), position en mm éditables ; exportée dans tous les formats (SVG, PNG, BMP, GIF, EPS, PDF) et posée après les simulations, avant le schéma |
| Intégration | menu Calculs ; rectangles (gauche, droite, points-milieux) ou trapèzes, n subdivisions (1..500), valeur approchée + encadrement inscrit/exinscrit ; la fenêtre redonne les bornes du repère ouvert |
| Session | le sauvegarde automatique de l'interface restaure désormais TOUT l'état (séries 2, arbres, simulations, schéma et tables, qui se perdaient depuis la v1.0) |
| Nota | l'affichage graphique d'aire hachurée sous une courbe existe déjà via « Annotations/Intégrales » (module graphique) ; l'intégration numérique complète le menu par la valeur + l'encadrement |

## État v1.5 — Schéma : les objets géométriques (man. p. 30-41)

Le Schéma est presque complet : tous les objets du menu sont portés en
deuxième milestone (les coniques et les textes « mathématiques »
viendront en v1.6).

| Inclus | Détail |
|---|---|
| Segment | par deux points ; médiane ou hauteur d'un triangle (pied par projection, comme l'original) ; extrémités nues/flèche/rond ; trait plein ou pointillé |
| Vecteur | départ nommé + arrivée nommée, ou composantes libres (u ; v) ; nom affiché en italique optionnel |
| Droite | 7 constructions (man. p. 31-32) : point + direction (deux points ou vecteur), point + vecteur normal, parallèle / perpendiculaire à une droite nommée, médiatrice, bissectrice d'un angle (3 points, le 2e est le sommet) ; trait clipping aux bords de la page, plein ou pointillé |
| Demi-droite | origine nommée + direction : point nommé, vecteur (u ; v) ou angle polaire en ° |
| Cercle | centre + rayon, centre + point du cercle, deux points diamétraux ; remplissage optionnel |
| Ellipse | centre + demi-axes ou rectangle passes par deux points opposés ; remplissage optionnel |
| Polygones | sommets quelconques, régulier à n côtés posé sur une arête, parallélogramme (A · B · C), 9 prédéfinis posés sur une arête (isocèle, équilatéral, rectangle en A, carré, rectangle, losange, pentagone, hexagone, octogone) avec h intégré au clic si besoin ; croix des sommets optionnelle ; remplissage optionnel |
| Angle | marque d'angle avec arc 16 segments, balayage toujours le plus court ; rayon auto (moitié de la plus courte branche) ou imposé |
| Zone | liste de sommets nommés remplie d'une couleur claire (fond du dessin) |
| Texte | texte ordinaire posé en (x ; y) : gras, italique, vertical, taille et couleur |
| Ordre de dessin | zones d'abord, puis les objets dans l'ordre de la liste, puis les textes au premier plan (man. p. 40) |
| Interface | 10 nouveaux boutons dans la barre du Schéma ; fenêtre d'édition générique (noms de points au clavier, valeurs au compteur, listes de choix) ; les listes déroulantes de points existants ne sont pas portées (saisie au clavier, comme le reste du socle) |
| Corrections | remplissage raster des polygones ouverts (l'arête de fermeture manquait depuis la v0.4, mise en évidence par les zones) ; PDF, SVG, PNG, BMP, GIF et EPS prennent le schéma en compte |


## État v1.6 — Coniques, textes mathématiques, inéquations, rapporteur

La quatrième famille de courbes (man. p. 19-24) et les derniers objets du
Schéma (coniques p. 35-37, inéquations p. 80, rapporteur p. 87-88) sont
portés, avec une correction d'aperçu qui date de la v1.3.

| Inclus | Détail |
|---|---|
| Texte mathématique | expressions LaTeX posées en (x ; y) : \frac{…}{…}, \sqrt{…}, indices et exposants, \pi et lettres grecques (α β γ δ ε λ μ ρ σ τ φ Φ ω Σ Δ), couleurs \blue \red \green \black ; rendu dans tous les exports |
| Conique | définition par foyer + directrice + excentricité (e < 1 → ellipse, e = 1 → parabole, e > 1 → hyperbole) ou équation cartésienne ax² + bxy + cy² + dx + ey + f = 0 ; éléments caractéristiques traçables à la demande : centre, foyer(s), directrice(s), axe(s), sommet(s), asymptote(s) (man. p. 35-37) |
| Dérivée / primitive | deux nouvelles natures de courbe : f′ par différences symétriques, primitive F par Simpson composé avec F(x₀) = y₀, pilotées par l'expression saisie in extenso (man. p. 19) |
| Droite par équation réduite | huitième construction : y = m·x + p saisis directement ; les étiquettes des objets du Schéma sont clampées à l'intérieur de la page |
| Courbe point par point | liste de points (x ; y ; pente optionnelle en degrés), au plus 20, lissage 0..200 ; avec pentes : arcs de Bézier (Hermite), sans : Catmull-Rom ; fermée si le dernier point = le premier ; valeurs en un point et table de valeurs compatibles (man. p. 22-24) |
| Inéquations | système d'au plus 10 contraintes linéaires a·x + b·y + c ≥ 0 ou ≤ 0 (strict ou élargi) ; la zone solution OU son complément hachurés à 45°, pas réglable (3 mm par défaut) ; intersection calculée en coordonnées du repère (Sutherland–Hodgman sur le rectangle de la feuille) (man. p. 80) |
| Rapporteur | centre en mm de page et rayon en mm vrais (40 à 100, indépendant du repère) ; lycée : graduations trigonométriques CCW en degrés et en radians (angles remarquables) ; collège : graduation horaire, 0 à l'ouest comme une règle, cercle entier ou demi-cercle posé sur sa corde ; quadrillage intérieur ; mode « cercle trigonométrique simple » (sans crans ni étiquettes) ; « valeurs remarquables » = rayons pointillés aux multiples de 30°/45° (approche simplifiée de l'option originale) (man. p. 87-88) |
| Interface | 13e bouton du Schéma (Rapporteur) ; fenêtres d'édition propres aux textes mathématiques, aux coniques et au rapporteur |
| Aperçu GUI | correction d'un écart depuis la v1.3 : le Schéma s'affiche désormais dans l'aperçu à l'écran (avant, il n'apparaissait que dans les exports) |
| Textes verticaux | raster bitmap aligné définitivement : textes verticaux = rotation −90° (lus de bas en haut), identiques au SVG et à l'angle « / » du manuel |
| Non porté | drag des objets du Schéma à la souris (tout objet, y compris le rapporteur, se place par coordonnées) ; les étiquettes radians aux multiples de 15° non remarquables |


## État v1.7 — Famille de fonctions fp(x)

La cinquième famille de courbes (man. p. 26-27) est portée : une expression
dépendant du paramètre `p` (le nom du paramètre est obligatoirement p) dessine
autant de courbes qu'il y a de valeurs de p.

| Inclus | Détail |
|---|---|
| Famille fp(x) | expression en `x` et `p`, multiplication implicite acceptée (exemples du manuel : `px^2 - 3px + 5`, `p sin x`, `(p/2)x^2 + log p`) ; intervalle et pas du paramètre : [−5 ; 5] pas 1 par défaut, soit 11 courbes ; bornes permutées acceptées, 256 courbes maximum (man. p. 26) |
| Palette | couleur différente pour chaque valeur de p, « choisie par l'ordinateur » : teintes réparties par angle d'or, S 75 %, V 85 % (approche simplifiée de l'original) |
| Étiquettes de p | valeur de p posée sur sa courbe à une abscisse d'affichage choisie (expression en p seule, « 1 » par défaut) ; position dessus / sur la courbe / dessous ; couleur de la courbe (ou de sa teinte de palette) ; hauteur 2,6 mm ; étiquette omise si l'abscisse est hors domaine |
| Aperçu GUI | options « progression » : dessin progressif courbe par courbe (90 ms) ou détaillé par tranches de points (25 ms), relancé à toute modification de la courbe ; les étiquettes n'apparaissent qu'à la fin ; options GUI uniquement — les exports dessinent toujours la famille complète |
| CLI | `-F/--famille EXPR` avec `--p-min/--p-max/--p-pas`, `--fam-palette`, `--fam-valeurs`, `--fam-x`, `--fam-pos dessus|sur|dessous` |
| Rendus | SVG, PNG, BMP, GIF, EPS et PDF (via rastérisation), couleurs par courbe et étiquettes incluses |
| Non applicable | point du schéma / tangente / intégrale sur une famille (plusieurs y par x) ; table de valeurs (erreur explicite) |


## État v1.9 — fonctions nommées f1..f10 et composition (man. p. 18)

Les expressions peuvent appeler les fonctions définies par l'utilisateur
et les composer entre elles, comme dans l'original.

| Inclus | Détail |
|---|---|
| Références | `f1`..`f10` dans toute expression (fonctions, dérivées, primitives, tables de valeurs, calculs) ; `fK` seul vaut `fK(x)` |
| Ordre de définition | une fonction fN ne peut utiliser que les fonctions qui la précèdent dans la liste — ni elle-même, ni une fonction postérieure (man. p. 18) ; les autres natures (dérivée, primitive, paramétrique, polaire, famille) voient toutes les fonctions définies |
| Composition | `f1of2(x)` = f1(f2(x)), avec `o` minuscule, `O` majuscule ou `°` ; chaînes `f1of2of3` ; `f4(f2(x))` équivaut à `f4of2(x)` (exemples du manuel) |
| Substitution | l'argument remplace x dans la définition, même composé : `f1(2x+1)` ; la résolution se fait à l'évaluation, donc modifier f1 met à jour f3 automatiquement |
| Numérotation | fN = N-ième courbe de nature « fonction » de la liste (les dix premières sont référençables) ; la liste et les sélecteurs affichent `f1 : y = …` |
| Tests | 220 tests, dont les exemples f3/f4/f5/f6 du manuel, composition collée/détachée/`°`, argument explicite, auto-référence refusée, table de valeurs et annotations |
| Non porté | séparateur décimal virgule (le point reste obligatoire, la virgule sépare les arguments) |


## État v1.10 — points particuliers sur une courbe (man. p. 82-83)

Jusqu'à 10 points particuliers par courbe de fonction ou paramétrée,
avec nom, police, position, couleur, cotes, tangente, normale et double
flèche tangente.

| Inclus | Détail |
|---|---|
| Point | abscisse (ou paramètre t) numérique ou **constante calculée** (`pi/2`, `sqrt(2)`) ; jusqu'à 10 points par courbe (bouton désactivé et changement de courbe refusé au-delà) |
| Nom | 3 caractères au plus, position parmi 8 autour du point + centre (nom masqué) ; défaut en haut à droite ; police Times / Arial / Courier (familles génériques, approximation des polices Windows), taille en mm, gras, italique, **couleur propre** |
| Traits | couleur choisie parmi les **16 couleurs** du dialogue ; **lignes de cote** en tirets jusqu'aux deux axes (cochées par défaut), **tangente** et **normale** tracées sur toute la page (normale perpendiculaire en coordonnées mathématiques, donc fausse visuellement en repère non orthonormé, comme le manuel), **double flèche tangente** en tirets à pointes pleines (20 mm, pour les extrema) |
| Compatibilité | les anciens points `--point` et des sessions antérieures gardent leur marqueur et leurs coordonnées (champ `style` absent) ; les nouveaux points n'affichent pas de marqueur |
| CLI | `--point-options C:x:nom:position:couleur:options` (position haut-gauche…bas-droite, couleur RRGGBB, options cote+tangente+normale+fleche) ; `--session` recharge désormais aussi points, tangentes et intégrales |
| Interface | fenêtre « Caractéristiques du point » : courbe, abscisse calculée, nom, police, grille 3×3 de position, 16 couleurs, 4 cases ; session auto-sauvegardée avec l'expression d'abscisse |
| Tests | 228 tests, dont cotes/tangente/normale en repère non orthonormé, double flèche, nom 3 caractères et positions, sérialisation compatible, SVG et PNG |
| Non porté | polices Windows installées (trois familles génériques), séparateur décimal virgule |


## État v1.8 — moteur d'expressions : syntaxe complète du manuel (p. 16-19)

La saisie des fonctions suit désormais la syntaxe complète décrite par le
manuel : les 9 opérateurs et les 21 fonctions, l'application sans
parenthèses, la factorielle réelle, les puissances fractionnaires et
l'intervalle de définition.

| Inclus | Détail |
|---|---|
| Liste des fonctions | les 21 fonctions du manuel (p. 17) : abs, arccos, arcsin, arctan (les alias asin/acos/atan restent acceptés), argch, argsh, argth, carré/carre, ch, cos, exp, frac, int, ln, log (décimal), racine, sh, sin, tan, th ; insensible à la casse ; `pi` et `e` reconnus |
| Application sans parenthèses | « 2 sin x », « p sin x », « log p » (man. p. 16 et 26) : l'argument est le facteur primaire suivant — les fonctions sont prioritaires sur `^` (p. 17), donc `sin x^2` = (sin x)² ; les fonctions à deux arguments (min, max, mod, pow, atan2) gardent leurs parenthèses |
| Opérateurs relationnels | `<`, `>`, `<=`, `>=` (et `≤`, `≥`) au plus bas niveau de priorité : une comparaison vaut 1 si vraie, NaN sinon — la courbe n'est pas dessinée hors intervalle : `(3/(x-1))(x>=2)`, `(3/(x-1))(x>1)(x<=5)` (man. p. 19) |
| Factorielle | postfixée `x!` : entiers exacts, réels par Γ(x+1) (Lanczos g = 7), pôles aux entiers négatifs → non dessinée ; `1.5!` ≈ 1,3293 ; priorité de l'application de fonction : `-3!` = −6, `3!^2` = 36, `2^3!` = 64 ; exemple du manuel `6/(x!(3-x)!)` passant par (0 ; 1), (1 ; 3), (2 ; 3), (3 ; 1) |
| Puissances fractionnaires | `x^y` réel pour x < 0 lorsque y = p/q avec q impair : `x^(1/3)` est dessinée sur tout ℝ, ainsi que `x^(2/3)` ; signe selon la parité de p ; dénominateur pair (`x^(1/2)`) → hors domaine (man. p. 18) |
| Priorités | parenthèses ; multiplication implicite (`3x+4` = (3*x)+4, `3x^4` = 3*(x^4)) ; fonctions ; signe moins unaire ; `^` (associatif à droite) ; `*` `/` ; `+` `-` ; relationnels (man. p. 17) |
| Tests | 213 tests, dont : factorielle et Γ (dont pôles), puissances à dénominateur impair/pair, intervalle de définition, application sans parenthèses, alias du manuel |
| Non porté | séparateur décimal virgule (le point reste obligatoire, la virgule sépare les arguments) |


## Feuille de route (parité option par option avec l'original 2.9.4)

- ✅ v0.1 — cœur traceur : courbes, repère, grille 5 × 5 mm, SVG/PNG, session
- ✅ v0.2 — module graphique : points, tangentes, intégrales hachurées + interface bilingue
- ✅ v0.3 — tableaux de signes et de variations (code de l'original) + génération depuis une courbe
- ✅ v0.4 — statistiques (module v0.4) : série à une variable (histogramme en
  classes, polygone des effectifs, boîte à moustaches, diagramme en bâtons,
  droite de Henry) — rendu comparé aux figures du manuel v2.9.4
- ✅ v0.5 — probabilités (module v0.5) : lois de probabilité (normale,
  binomiale, Poisson, exponentielle) + visualisation (style « Loi de
  probabilité »)
- ✅ v0.6 — suites numériques (module v0.6) : suites explicites `u_n = f(n)`
  (escalier) et récurrentes `u_{n+1} = f(u_n)` (toile d'araignée)
- ✅ v0.7 — suites v2 : parité complète (variable `x`, premier indice n₀,
  premier terme u₀, vraie toile d'araignée dans le repère, éditeur GUI)
- ✅ v0.8 — statistiques à 2 variables (module v0.8) : nuage de points,
  8 régressions (moindres carrés pondérés, Mayer, polynômes *), rôles y/x,
  covariance, corrélation + corrélation corrigée
- ✅ v0.9 — arbres de probabilités (module v0.9) : grille code/nom/probabilité
  (préfixe & = barre), niveaux à largeur égale + terminaux à hauteur égale,
  Ω au pied, « sans grille »
- ✅ v1.0 — simulations statistiques (module simu) : 7 modèles probabilistes,
  4 graphiques (points / histogrammes / histogramme de l'ensemble / boîtes),
  barres par valeur pour les lois discrètes, échelle automatique, courbe
  théorique, fluctuation des moyennes à 95 %, graine rejouée à l'identique
  (Le bouton « Séries ordonnées » de l'original ne concerne que la grille
  de données du GUI — aucun rendu exporté — et n'est pas porté.)
- ✅ v1.1 — calculs : résolution approchée d'équations (f = g ou f = 0,
  dichotomie) + extrema locaux automatiques, marquage sur la feuille
  (La table de valeurs et les méthodes d'intégration par rectangles /
  trapèzes du menu Calculs (man. p. 96-99) restent à porter.)
- ✅ v1.4 — table de valeurs (auto/manuel, fractions, copie, dessin) +
  intégration numérique (4 méthodes, encadrement) au menu Calculs
- ✅ v1.2 — exports BMP 24 bits, GIF 256 couleurs (LZW) et EPS niveau 2
  (image intégrée ASCIIHex — pas vectoriel ; JPG et EMF/WMF non portés)
- ✅ v1.3 — socle Schéma (points nommés + Bézier), Préférences
  (`Preferences_sqn.txt`, format du manuel), impression PDF A4 (`--pdf`)
- ✅ v1.5 — objets du Schéma : segments (médiane/hauteur), vecteurs,
  droites (7 constructions), demi-droites, cercles, ellipses, polygones
  (9 prédéfinis, réguliers, parallélogramme), angles, zones, textes
  ordinaires ; zones d'abord, objets dans l'ordre de la liste, textes
  au premier plan (man. p. 40) ; correction du remplissage raster
- ✅ v1.6 — coniques, textes mathématiques (LaTeX), dérivée/primitive,
  droite d'équation réduite, courbe définie point par point, inéquations
  (hachures), rapporteur d'angles (le drag des objets du Schéma à la
  souris reste non porté)
- ✅ v1.7 — famille de fonctions fp(x) : paramètre p ([−5 ; 5] pas 1 par
  défaut, 256 courbes max), palette « choisie par l'ordinateur »,
  étiquettes des valeurs de p (abscisse d'affichage, dessus/sur/dessous),
  progression courbe par courbe dans l'aperçu GUI (les annotations
  ponctuelles et la table de valeurs ne s'appliquent pas à une famille)
- ✅ v1.8 — moteur d'expressions : les 21 fonctions du manuel
  (arccos/arcsin/arctan, argsh/argch/argth, sh/ch/th, int, frac, carré,
  racine…), application sans parenthèses (« 2 sin x », « log p »),
  opérateurs relationnels et intervalle de définition, factorielle réelle
  Γ(x+1), puissances x^(p/q) à dénominateur impair sur tout ℝ
- ✅ v1.9 — fonctions nommées f1..f10 : références dans toute expression
  (fK seul = fK(x)), restriction aux fonctions antérieures, composition
  f1of2 / f1°f2 / f1(f2(x)), substitution de l'argument, numérotation
  affichée dans la liste et les sélecteurs (man. p. 18)
- ✅ v1.10 — points particuliers sur une courbe : nom (3 car.) et police,
  8 positions autour du point (centre = nom masqué), 16 couleurs, cotes
  en tirets vers les axes, tangente, normale, double flèche tangente,
  abscisse calculée, 10 points par courbe (man. p. 82-83)

## Crédits et licence

- Code Rust : projet indépendant sous licence **MIT** ([LICENSE](LICENSE)).
- Crédits au concept : **Patrice Rabiller** et **Patrick Pradeau** pour
  [Sine qua non](http://www.patrice-rabiller.fr/SineQuaNon/menusqn.htm)
  (gratuit, sources Delphi 2010 publiées). Merci à eux pour l'idée, le
  cahier des charges implicite et la grille 5 × 5 mm.
