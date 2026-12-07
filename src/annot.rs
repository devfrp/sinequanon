//! Annotations du tracé : points sur courbes, tangentes (dérivée
//! numérique) et intégrales hachurées (somme des trapèzes) — l'équivalent
//! des menus « Point » et « Intégrales » du Sine qua non original.

use crate::curve::{Curve, CurveKind, Poly};
use crate::expr::{Node, VarSet};
use crate::grid::Page;
use serde::{Deserialize, Serialize};

/// Nombre maximal de points particuliers par courbe (man. p. 82).
pub const MAX_POINTS_PAR_COURBE: usize = 10;

/// Position du nom autour du point (man. p. 82). `Centre` masque le nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PositionNom {
    HautGauche,
    Haut,
    #[default]
    HautDroite,
    Gauche,
    Centre,
    Droite,
    BasGauche,
    Bas,
    BasDroite,
}

/// Famille de police du nom d'un point. L'original propose les polices
/// installées de Windows ; on se limite aux trois familles génériques
/// (Times / Arial / Courier), documentées comme une approximation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PoliceFamille {
    #[default]
    Serif,
    Sans,
    Mono,
}

/// Police du nom d'un point (bouton « Police… » de l'original) : la
/// taille est en millimètres (10 pt ≈ 3,5 mm).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PoliceNom {
    #[serde(default)]
    pub famille: PoliceFamille,
    #[serde(default = "def_taille_nom")]
    pub taille: f64,
    #[serde(default)]
    pub gras: bool,
    #[serde(default = "def_italique")]
    pub italique: bool,
    /// couleur du nom, indépendante de celle des traits (man. p. 82-84)
    #[serde(default)]
    pub couleur: [u8; 3],
}

fn def_taille_nom() -> f64 {
    3.5
}

fn def_italique() -> bool {
    true
}

impl Default for PoliceNom {
    fn default() -> Self {
        PoliceNom {
            famille: PoliceFamille::Serif,
            taille: def_taille_nom(),
            gras: false,
            italique: true,
            couleur: [0, 0, 0],
        }
    }
}

/// Caractéristiques d'un point particulier (man. p. 82-83).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StylePoint {
    /// abscisse saisie (constante calculée éventuelle, man. p. 82) ;
    /// `PointAnnot::x` garde la valeur numérique évaluée
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub abscisse: String,
    /// nom affiché (3 caractères au plus) ; vide = pas de nom
    #[serde(default)]
    pub nom: String,
    #[serde(default)]
    pub position: PositionNom,
    #[serde(default)]
    pub police: PoliceNom,
    /// couleur des cotes, tangentes, normales et flèches
    #[serde(default)]
    pub couleur: [u8; 3],
    /// lignes de cote proposées spontanément (man. p. 82)
    #[serde(default = "def_true")]
    pub cote: bool,
    #[serde(default)]
    pub tangente: bool,
    #[serde(default)]
    pub normale: bool,
    #[serde(default)]
    pub double_fleche: bool,
}

fn def_true() -> bool {
    true
}

impl Default for StylePoint {
    fn default() -> Self {
        StylePoint {
            abscisse: String::new(),
            nom: String::new(),
            position: PositionNom::default(),
            police: PoliceNom::default(),
            couleur: [0, 0, 0],
            cote: true,
            tangente: false,
            normale: false,
            double_fleche: false,
        }
    }
}

impl StylePoint {
    /// Un point particulier ne dessine rien s'il n'a ni nom ni trait.
    pub fn visible(&self) -> bool {
        !self.nom.trim().is_empty()
            || self.cote
            || self.tangente
            || self.normale
            || self.double_fleche
    }
}

/// Point placé sur une courbe. Pour une fonction, `x` est l'abscisse ;
/// pour une courbe paramétrée ou polaire, c'est le paramètre t (ou θ).
/// `style` absent = ancien point (marqueur + coordonnées) des sessions
/// antérieures à la v1.10 ; présent = point particulier du manuel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointAnnot {
    pub curve: usize,
    pub x: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<StylePoint>,
}

impl PointAnnot {
    /// Ancien point (marqueur rond + coordonnées), conservé pour la
    /// compatibilité des sessions et de `--point`.
    pub fn simple(curve: usize, x: f64) -> Self {
        PointAnnot {
            curve,
            x,
            style: None,
        }
    }

    /// Nouveau point particulier avec les options par défaut du manuel.
    pub fn particulier(curve: usize, x: f64) -> Self {
        PointAnnot {
            curve,
            x,
            style: Some(StylePoint::default()),
        }
    }
}

/// Nombre de points (toutes natures) déjà placés sur une courbe.
pub fn points_sur_courbe(points: &[PointAnnot], curve: usize) -> usize {
    points.iter().filter(|p| p.curve == curve).count()
}

/// Les 16 couleurs de la grille de l'original (man. p. 82-84), dans
/// l'ordre des deux rangées du dialogue.
pub const PALETTE_POINT: [[u8; 3]; 16] = [
    [0, 0, 0],
    [128, 0, 0],
    [0, 128, 0],
    [128, 128, 0],
    [0, 0, 128],
    [128, 0, 128],
    [0, 128, 128],
    [192, 192, 192],
    [128, 128, 128],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];

/// Tangente à une courbe en un point (fonctions uniquement).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TangenteAnnot {
    pub curve: usize,
    pub x: f64,
}

/// Intégrale hachurée : aire entre la courbe et l'axe des abscisses
/// sur [a, b] (fonctions uniquement).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IntegraleAnnot {
    pub curve: usize,
    pub a: f64,
    pub b: f64,
}

/// Segment en coordonnées page (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seg {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// Ancrage horizontal d'un texte (la ligne de base est déjà calculée).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ancre {
    Start,
    Middle,
    End,
}

/// Nom d'un point prêt à dessiner.
#[derive(Debug, Clone, PartialEq)]
pub struct TexteAnnot {
    pub mm: (f64, f64),
    pub txt: String,
    /// hauteur de casse en mm
    pub taille: f64,
    pub couleur: [u8; 3],
    pub gras: bool,
    pub italique: bool,
    pub famille: PoliceFamille,
    pub ancre: Ancre,
}

/// Double flèche tangente : extrémités = pointes (mm), `tete` = longueur
/// des pointes en mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlecheAnnot {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub tete: f64,
}

/// Annotation prête à dessiner (coordonnées page en mm).
#[derive(Debug, Clone)]
pub enum AnnotDraw {
    Point {
        mm: (f64, f64),
        label: String,
        color: [u8; 3],
    },
    /// Point particulier (v1.10) : nom, cotes, tangente, normale,
    /// double flèche (man. p. 82-83).
    PointParticulier {
        /// position du point (mm), pour les tests et les outils
        #[allow(dead_code)]
        mm: (f64, f64),
        /// couleur des traits
        couleur: [u8; 3],
        cotes: Vec<Seg>,
        tangente: Option<Seg>,
        normale: Option<Seg>,
        fleche: Option<FlecheAnnot>,
        nom: Option<TexteAnnot>,
    },
    Tangente {
        /// segment (mm)
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        /// point de tangence
        mm: (f64, f64),
        label: String,
        color: [u8; 3],
    },
    Integrale {
        /// contour fermé de l'aire (courbe + fermeture sur l'axe)
        path: Poly,
        /// valeur approchée, formatée (aire algébrique)
        label: String,
        label_mm: (f64, f64),
        color: [u8; 3],
    },
}

/// Évalue une courbe de type fonction en x.
fn eval_fn(ast: &Node, x: f64) -> f64 {
    ast.eval(
        &VarSet {
            x: Some(x),
            ..Default::default()
        },
        &mut Vec::new(),
    )
}

/// Dérivée numérique (différences centrées).
fn derivative(ast: &Node, x: f64) -> f64 {
    let h = 1e-5 * (1.0 + x.abs());
    (eval_fn(ast, x + h) - eval_fn(ast, x - h)) / (2.0 * h)
}

/// Aire algébrique entre la courbe et l'axe x sur [a, b] (trapèzes).
fn integrale(ast: &Node, a: f64, b: f64) -> f64 {
    let n = 2000usize;
    let h = (b - a) / n as f64;
    let mut s = (eval_fn(ast, a) + eval_fn(ast, b)) / 2.0;
    for i in 1..n {
        s += eval_fn(ast, a + i as f64 * h);
    }
    s * h
}

/// Segments de la trame de hachures (droites à 45°, `s = x + y` constant)
/// intérieurs au polygone, espacés de `period` mm. Utilisé par le rendu
/// écran (l'export SVG utilise une `<pattern>`, le PNG un balayage).
pub fn hatch_segments(path: &Poly, period: f64) -> Vec<((f64, f64), (f64, f64))> {
    let mut out = Vec::new();
    if path.len() < 2 || period <= 0.0 {
        return out;
    }
    let mut smin = f64::MAX;
    let mut smax = f64::MIN;
    for &(x, y) in path {
        smin = smin.min(x + y);
        smax = smax.max(x + y);
    }
    let mut level = smin + period;
    while level < smax {
        // intersections du niveau avec chaque arête
        let mut hits: Vec<f64> = Vec::new();
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for w in path.windows(2) {
            let (p, q) = (w[0], w[1]);
            let (s1, s2) = (p.0 + p.1, q.0 + q.1);
            if (s1 - level) * (s2 - level) < 0.0 {
                let t = (level - s1) / (s2 - s1);
                hits.push(p.0 + t * (q.0 - p.0));
                pts.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
            }
        }
        // points triés par abscisse : les paires consécutives délimitent
        // les portions intérieures
        let mut order: Vec<usize> = (0..pts.len()).collect();
        order.sort_by(|&a, &b| hits[a].total_cmp(&hits[b]));
        for chunk in order.chunks(2) {
            if chunk.len() == 2 {
                out.push((pts[chunk[0]], pts[chunk[1]]));
            }
        }
        level += period;
    }
    out
}

/// Valeur (x, y) d'un point sur la courbe visée, ou None (indice hors
/// bornes, expression invalide, valeur non finie).
pub fn point_value(curves: &[Curve], p: &PointAnnot) -> Option<(f64, f64)> {
    let c = curves.get(p.curve)?;
    let (ux, uy) = match &c.kind {
        CurveKind::Fonction { expr } => {
            let env = crate::curve::env_curve(curves, p.curve);
            let ast = crate::expr::parse_with(expr, &env).ok()?;
            (p.x, eval_fn(&ast, p.x))
        }
        CurveKind::Parametree { xt, yt, .. } => {
            let env = crate::curve::fonction_defs(curves);
            let (ax, ay) = (
                crate::expr::parse_with(xt, &env).ok()?,
                crate::expr::parse_with(yt, &env).ok()?,
            );
            let vars = VarSet {
                t: Some(p.x),
                ..Default::default()
            };
            let mut unk = Vec::new();
            (ax.eval(&vars, &mut unk), ay.eval(&vars, &mut unk))
        }
        CurveKind::Polaire { r, .. } => {
            let env = crate::curve::fonction_defs(curves);
            let ar = crate::expr::parse_with(r, &env).ok()?;
            let vars = VarSet {
                theta: Some(p.x),
                ..Default::default()
            };
            let mut unk = Vec::new();
            let rad = ar.eval(&vars, &mut unk);
            (rad * p.x.cos(), rad * p.x.sin())
        }
        CurveKind::Derivee { .. } | CurveKind::Primitive { .. } | CurveKind::Ppk { .. } => {
            let env = crate::curve::fonction_defs(curves);
            let y = crate::curve::y_nature_env(&c.kind, p.x, &env)?;
            (p.x, y)
        }
        CurveKind::Famille { .. } => {
            // une famille donne plusieurs y pour un x (man. p. 26) :
            // ni point isolé ni tangente ni aire sur une famille
            return None;
        }
    };
    (ux.is_finite() && uy.is_finite()).then_some((ux, uy))
}

/// (pente, ordonnée à l'origine) de la tangente à une fonction, ou None.
pub fn tangente_value(curves: &[Curve], t: &TangenteAnnot) -> Option<(f64, f64)> {
    let c = curves.get(t.curve)?;
    let CurveKind::Fonction { expr } = &c.kind else {
        return None;
    };
    let env = crate::curve::env_curve(curves, t.curve);
    let ast = crate::expr::parse_with(expr, &env).ok()?;
    let fa = eval_fn(&ast, t.x);
    if !fa.is_finite() {
        return None;
    }
    let d = derivative(&ast, t.x);
    (d.is_finite()).then_some((d, fa - d * t.x))
}

/// Valeur approchée de l'intégrale sur [a, b], ou None.
pub fn integrale_value(curves: &[Curve], it: &IntegraleAnnot) -> Option<f64> {
    let c = curves.get(it.curve)?;
    let CurveKind::Fonction { expr } = &c.kind else {
        return None;
    };
    if !it.a.is_finite() || !it.b.is_finite() || (it.a - it.b).abs() < 1e-12 {
        return None;
    }
    let env = crate::curve::env_curve(curves, it.curve);
    let ast = crate::expr::parse_with(expr, &env).ok()?;
    let (lo, hi) = if it.a < it.b {
        (it.a, it.b)
    } else {
        (it.b, it.a)
    };
    let v = integrale(&ast, lo, hi);
    v.is_finite().then_some(v)
}

/// Épaisseurs des traits des points particuliers (mm), d'après les
/// valeurs standard des préférences (2 dixièmes de mm).
pub const COTE_EPAISSEUR: f64 = 0.3;
pub const TANGENTE_EPAISSEUR: f64 = 0.3;
pub const FLECHE_EPAISSEUR: f64 = 0.45;
/// Longueur de la double flèche (mm), mesurée sur la figure du
/// manuel p. 83 (une unité de 20 mm).
pub const FLECHE_LONGUEUR: f64 = 20.0;
/// Longueur d'une pointe de la double flèche (mm).
pub const FLECHE_TETE: f64 = 2.8;

/// Point de la courbe au paramètre `x`, sans style.
fn point_at(curves: &[Curve], curve: usize, x: f64) -> Option<(f64, f64)> {
    point_value(
        curves,
        &PointAnnot {
            curve,
            x,
            style: None,
        },
    )
}

fn normalise(v: (f64, f64)) -> Option<(f64, f64)> {
    let n = (v.0 * v.0 + v.1 * v.1).sqrt();
    (n.is_finite() && n > 1e-12).then_some((v.0 / n, v.1 / n))
}

/// Vecteur tangent unitaire dans le plan mathématique (dérivée
/// numérique centrée, puis unilatérale aux bords du domaine).
fn tangente_math(curves: &[Curve], p: &PointAnnot) -> Option<((f64, f64), (f64, f64))> {
    let (x0, y0) = point_value(curves, p)?;
    let h = 1e-5 * (1.0 + p.x.abs());
    let avant = point_at(curves, p.curve, p.x - h);
    let apres = point_at(curves, p.curve, p.x + h);
    let d = match (avant, apres) {
        (Some((xa, ya)), Some((xb, yb))) => (xb - xa, yb - ya),
        (None, Some((xb, yb))) => (xb - x0, yb - y0),
        (Some((xa, ya)), None) => (x0 - xa, y0 - ya),
        _ => return None,
    };
    Some(((x0, y0), normalise(d)?))
}

/// Direction d'un vecteur mathématique à l'écran (mm), en tenant compte
/// des unités et des échelles logarithmiques.
fn direction_mm(page: &Page, p: (f64, f64), d: (f64, f64)) -> Option<(f64, f64)> {
    let delta = 1e-4 * (1.0 + p.0.abs() + p.1.abs());
    let q = (p.0 + d.0 * delta, p.1 + d.1 * delta);
    let (m0, m1) = (
        (page.mm_x(p.0), page.mm_y(p.1)),
        (page.mm_x(q.0), page.mm_y(q.1)),
    );
    if !m0.0.is_finite() || !m0.1.is_finite() || !m1.0.is_finite() || !m1.1.is_finite() {
        return None;
    }
    normalise((m1.0 - m0.0, m1.1 - m0.1))
}

/// Découpe un segment aux bords de la page (rectangle [0,w]×[0,h]).
fn clip_segment(page: &Page, a: (f64, f64), b: (f64, f64)) -> Option<Seg> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let mut t0 = 0.0f64;
    let mut t1 = 1.0f64;
    for (o, d, lo, hi) in [
        (a.0, dx, 0.0, page.width_mm),
        (a.1, dy, 0.0, page.height_mm),
    ] {
        if d.abs() < 1e-12 {
            if o < lo - 1e-9 || o > hi + 1e-9 {
                return None;
            }
        } else {
            let p0 = (lo - o) / d;
            let p1 = (hi - o) / d;
            t0 = t0.max(p0.min(p1));
            t1 = t1.min(p0.max(p1));
            if t0 > t1 {
                return None;
            }
        }
    }
    let (x0, y0) = (a.0 + t0 * dx, a.1 + t0 * dy);
    let (x1, y1) = (a.0 + t1 * dx, a.1 + t1 * dy);
    ((x1 - x0).abs() + (y1 - y0).abs() > 1e-9).then_some(Seg { x0, y0, x1, y1 })
}

/// Droite passant par `mm` de direction `dir` (mm), découpée à la page.
fn clip_droite(page: &Page, mm: (f64, f64), dir: (f64, f64)) -> Option<Seg> {
    let a = (mm.0 - dir.0 * 1e4, mm.1 - dir.1 * 1e4);
    let b = (mm.0 + dir.0 * 1e4, mm.1 + dir.1 * 1e4);
    clip_segment(page, a, b)
}

/// Position et ancrage du nom autour du point (man. p. 82) ; `None`
/// pour la position centrale, qui masque le nom.
fn position_nom(pos: PositionNom, mm: (f64, f64), taille: f64) -> Option<((f64, f64), Ancre)> {
    let ecart = 0.8;
    let milieu = mm.1 + 0.35 * taille;
    match pos {
        PositionNom::HautGauche => Some(((mm.0 - ecart, mm.1 - ecart), Ancre::End)),
        PositionNom::Haut => Some(((mm.0, mm.1 - ecart), Ancre::Middle)),
        PositionNom::HautDroite => Some(((mm.0 + ecart, mm.1 - ecart), Ancre::Start)),
        PositionNom::Gauche => Some(((mm.0 - ecart, milieu), Ancre::End)),
        PositionNom::Centre => None,
        PositionNom::Droite => Some(((mm.0 + ecart, milieu), Ancre::Start)),
        // sous le point : la ligne de base est décalée d'une hauteur de
        // casse (0,8 × taille) pour laisser un écart visible
        PositionNom::BasGauche => Some(((mm.0 - ecart, mm.1 + ecart + 0.8 * taille), Ancre::End)),
        PositionNom::Bas => Some(((mm.0, mm.1 + ecart + 0.8 * taille), Ancre::Middle)),
        PositionNom::BasDroite => Some(((mm.0 + ecart, mm.1 + ecart + 0.8 * taille), Ancre::Start)),
    }
}

/// Construit la liste des annotations à dessiner. Les erreurs (indice de
/// courbe invalide, tangente/intégrale sur une courbe non fonction, hors
/// domaine, courbe masquée) sont ignorées : l'annotation est simplement
/// absente.
pub fn draw_list(
    page: &Page,
    curves: &[Curve],
    points: &[PointAnnot],
    tangentes: &[TangenteAnnot],
    integrales: &[IntegraleAnnot],
) -> Vec<AnnotDraw> {
    let mut out = Vec::new();

    for p in points {
        let Some(c) = curves.get(p.curve) else {
            continue;
        };
        if !c.visible {
            continue;
        }
        let Some((ux, uy)) = point_value(curves, p) else {
            continue;
        };
        let mm = (page.mm_x(ux), page.mm_y(uy));
        if !mm.0.is_finite() || !mm.1.is_finite() {
            continue;
        }
        let Some(style) = &p.style else {
            // ancien point : marqueur + coordonnées (compatibilité)
            out.push(AnnotDraw::Point {
                mm,
                label: format!("({:.3} ; {:.3})", ux, uy),
                color: c.color,
            });
            continue;
        };
        if !style.visible() {
            continue;
        }

        // cotes : du point jusqu'aux axes, découpées à la page
        let mut cotes = Vec::new();
        if style.cote {
            let axe_y = page.mm_y(0.0);
            if axe_y.is_finite() {
                if let Some(s) = clip_segment(page, mm, (mm.0, axe_y)) {
                    cotes.push(s);
                }
            }
            let axe_x = page.mm_x(0.0);
            if axe_x.is_finite() {
                if let Some(s) = clip_segment(page, mm, (axe_x, mm.1)) {
                    cotes.push(s);
                }
            }
        }

        // tangente et normale : droites entières, comme l'original
        let tang = tangente_math(curves, p);
        let mut tangente = None;
        let mut normale = None;
        if let Some(((_, _), t)) = tang {
            if style.tangente {
                if let Some(d) = direction_mm(page, (ux, uy), t) {
                    tangente = clip_droite(page, mm, d);
                }
            }
            if style.normale {
                let n = (-t.1, t.0);
                if let Some(d) = direction_mm(page, (ux, uy), n) {
                    normale = clip_droite(page, mm, d);
                }
            }
        }

        // double flèche tangente, centrée sur le point
        let mut fleche = None;
        if style.double_fleche {
            if let Some(((_, _), t)) = tang {
                if let Some(d) = direction_mm(page, (ux, uy), t) {
                    let l = FLECHE_LONGUEUR.min(page.width_mm);
                    let demi = l / 2.0;
                    fleche = Some(FlecheAnnot {
                        x0: mm.0 - d.0 * demi,
                        y0: mm.1 - d.1 * demi,
                        x1: mm.0 + d.0 * demi,
                        y1: mm.1 + d.1 * demi,
                        tete: FLECHE_TETE.min(l * 0.3),
                    });
                }
            }
        }

        // nom : 3 caractères au plus, position centrale = masqué
        let nom = {
            let txt: String = style.nom.trim().chars().take(3).collect();
            let taille = style.police.taille.clamp(0.5, 30.0);
            match position_nom(style.position, mm, taille) {
                Some((pos, ancre)) if !txt.is_empty() => Some(TexteAnnot {
                    mm: pos,
                    txt,
                    taille,
                    couleur: style.police.couleur,
                    gras: style.police.gras,
                    italique: style.police.italique,
                    famille: style.police.famille,
                    ancre,
                }),
                _ => None,
            }
        };

        out.push(AnnotDraw::PointParticulier {
            mm,
            couleur: style.couleur,
            cotes,
            tangente,
            normale,
            fleche,
            nom,
        });
    }

    for t in tangentes {
        let Some(c) = curves.get(t.curve) else {
            continue;
        };
        if !c.visible {
            continue;
        }
        let Some((d, b0)) = tangente_value(curves, t) else {
            continue;
        };
        let Some(fa) = point_at(curves, t.curve, t.x).map(|(_, y)| y) else {
            continue;
        };
        // demi-fenêtre : un quart de largeur visible
        let w = (page.x_range().1 - page.x_range().0).abs() / 8.0;
        let (x0, x1) = (t.x - w, t.x + w);
        let (y0, y1) = (fa + d * (x0 - t.x), fa + d * (x1 - t.x));
        let (m0, m1) = (
            (page.mm_x(x0), page.mm_y(y0)),
            (page.mm_x(x1), page.mm_y(y1)),
        );
        if !m0.0.is_finite() || !m0.1.is_finite() || !m1.0.is_finite() || !m1.1.is_finite() {
            continue;
        }
        let signe = if b0 >= 0.0 { "+" } else { "-" };
        let label = format!("y = {:.3}x {} {:.3}", d.abs(), signe, b0.abs());
        out.push(AnnotDraw::Tangente {
            x0: m0.0,
            y0: m0.1,
            x1: m1.0,
            y1: m1.1,
            mm: (page.mm_x(t.x), page.mm_y(fa)),
            label,
            color: c.color,
        });
    }

    for it in integrales {
        let Some(c) = curves.get(it.curve) else {
            continue;
        };
        if !c.visible {
            continue;
        }
        let Some(value) = integrale_value(curves, it) else {
            continue;
        };
        let (lo, hi) = if it.a < it.b {
            (it.a, it.b)
        } else {
            (it.b, it.a)
        };
        let n = 400usize;
        let y_axis = page.mm_y(0.0);
        if !y_axis.is_finite() {
            continue;
        }
        let mut path: Poly = Vec::with_capacity(n + 2);
        path.push((page.mm_x(lo), y_axis));
        // label placé au point le plus éloigné de l'axe (plus lisible)
        let mut label_mm = (page.mm_x((lo + hi) / 2.0), y_axis);
        let mut best_depth = -1.0f64;
        let mut ok = true;
        for i in 0..=n {
            let x = lo + (hi - lo) * i as f64 / n as f64;
            let Some((_, y)) = point_at(curves, it.curve, x) else {
                ok = false;
                break;
            };
            let (mx, my) = (page.mm_x(x), page.mm_y(y));
            if !mx.is_finite() || !my.is_finite() {
                ok = false;
                break;
            }
            let depth = (my - y_axis).abs();
            if depth > best_depth {
                best_depth = depth;
                label_mm = (mx, my);
            }
            path.push((mx, my));
        }
        if !ok {
            continue;
        }
        let last = *path.last().unwrap();
        path.push((last.0, y_axis));
        out.push(AnnotDraw::Integrale {
            path,
            label: format!("{:.4}", value),
            label_mm,
            color: c.color,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::Curve;

    #[test]
    fn point_sur_fonction() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let out = draw_list(&page, &curves, &[PointAnnot::simple(0, 2.0)], &[], &[]);
        match &out[..] {
            [AnnotDraw::Point { mm, label, .. }] => {
                assert!((mm.0 - page.mm_x(2.0)).abs() < 1e-9);
                assert!((mm.1 - page.mm_y(4.0)).abs() < 1e-9);
                assert_eq!(label, "(2.000 ; 4.000)");
            }
            other => panic!("annotation inattendue : {other:?}"),
        }
    }

    #[test]
    fn tangente_en_x() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let out = draw_list(
            &page,
            &curves,
            &[],
            &[TangenteAnnot { curve: 0, x: 2.0 }],
            &[],
        );
        match &out[..] {
            [AnnotDraw::Tangente { label, mm, .. }] => {
                // y = 4x - 4 en x = 2
                assert!(label.contains("4.000"), "label = {label}");
                assert!((mm.1 - page.mm_y(4.0)).abs() < 1e-6);
            }
            other => panic!("annotation inattendue : {other:?}"),
        }
    }

    #[test]
    fn integrale_de_x2() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let out = draw_list(
            &page,
            &curves,
            &[],
            &[],
            &[IntegraleAnnot {
                curve: 0,
                a: 0.0,
                b: 2.0,
            }],
        );
        match &out[..] {
            [AnnotDraw::Integrale { label, path, .. }] => {
                // ∫₀² x² dx = 8/3 (label arrondi à 4 décimales)
                let v: f64 = label.parse().unwrap();
                assert!((v - 8.0 / 3.0).abs() < 5e-5, "label = {label}");
                // contour fermé : premier et dernier points sur l'axe
                assert!((path.first().unwrap().1 - page.mm_y(0.0)).abs() < 1e-9);
                assert!((path.last().unwrap().1 - page.mm_y(0.0)).abs() < 1e-9);
            }
            other => panic!("annotation inattendue : {other:?}"),
        }
    }

    #[test]
    fn valeurs_des_helpers() {
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let y = point_value(&curves, &PointAnnot::simple(0, 3.0)).unwrap().1;
        assert!((y - 9.0).abs() < 1e-9);
        let (d, b) = tangente_value(&curves, &TangenteAnnot { curve: 0, x: 2.0 }).unwrap();
        assert!((d - 4.0).abs() < 1e-4);
        assert!((b + 4.0).abs() < 1e-3);
        let v = integrale_value(
            &curves,
            &IntegraleAnnot {
                curve: 0,
                a: -1.0,
                b: 1.0,
            },
        )
        .unwrap();
        assert!((v - 2.0 / 3.0).abs() < 1e-6);
        // bornes inversées : même valeur
        let v2 = integrale_value(
            &curves,
            &IntegraleAnnot {
                curve: 0,
                a: 1.0,
                b: -1.0,
            },
        )
        .unwrap();
        assert!((v2 - v).abs() < 1e-12);
    }

    #[test]
    fn references_f1_f10_dans_les_annotations() {
        // f2(x) = f1(x)+1 avec f1(x) = x² (man. p. 18)
        let curves = vec![
            Curve::fonction("x^2", [0, 0, 204]),
            Curve::fonction("f1+1", [0, 0, 204]),
        ];
        let (_, y) = point_value(&curves, &PointAnnot::simple(1, 3.0)).unwrap();
        assert!((y - 10.0).abs() < 1e-9);
        let (d, b) = tangente_value(&curves, &TangenteAnnot { curve: 1, x: 3.0 }).unwrap();
        assert!((d - 6.0).abs() < 1e-3);
        assert!((b - (10.0 - 18.0)).abs() < 1e-2);
        let v = integrale_value(
            &curves,
            &IntegraleAnnot {
                curve: 1,
                a: 0.0,
                b: 1.0,
            },
        )
        .unwrap();
        assert!((v - (1.0 / 3.0 + 1.0)).abs() < 1e-5);
    }

    #[test]
    fn hachures_dans_le_polygone() {
        // carré unité 10 × 10 : chaque droite à 45° qui le traverse donne un
        // segment intérieur, d'extrémités sur le contour
        let carre = vec![
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
            (0.0, 0.0),
        ];
        let segs = hatch_segments(&carre, 2.0);
        assert!(!segs.is_empty());
        for ((x0, y0), (x1, y1)) in &segs {
            for &(x, y) in &[(*x0, *y0), (*x1, *y1)] {
                assert!(
                    (0.0..=10.0).contains(&x) && (0.0..=10.0).contains(&y),
                    "extrémité hors contour : ({x}, {y})"
                );
            }
            assert!((x0 + y0 - x1 - y1).abs() < 1e-9, "segment non diagonal");
        }
        // polygone dégénéré : rien
        assert!(hatch_segments(&Vec::new(), 2.0).is_empty());
    }

    #[test]
    fn erreurs_ignorees() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        // indice hors bornes, tangente sur courbe inexistante, domaine vide
        let out = draw_list(
            &page,
            &curves,
            &[PointAnnot::simple(5, 1.0)],
            &[TangenteAnnot { curve: 3, x: 1.0 }],
            &[IntegraleAnnot {
                curve: 0,
                a: f64::NAN,
                b: 2.0,
            }],
        );
        assert!(out.is_empty());
    }

    #[test]
    fn courbe_masquee_sans_annotation() {
        let page = Page::default();
        let mut c = Curve::fonction("x^2", [0, 0, 204]);
        c.visible = false;
        let curves = vec![c];
        let out = draw_list(
            &page,
            &curves,
            &[PointAnnot::simple(0, 1.0)],
            &[TangenteAnnot { curve: 0, x: 1.0 }],
            &[IntegraleAnnot {
                curve: 0,
                a: 0.0,
                b: 1.0,
            }],
        );
        assert!(out.is_empty());
        // mais les helpers de valeur restent utilisables (panneau)
        assert!(point_value(&curves, &PointAnnot::simple(0, 1.0)).is_some());
    }

    #[test]
    fn point_sur_polaire() {
        let page = Page::default();
        let curves = vec![Curve::with_kind(
            CurveKind::Polaire {
                r: "1".into(),
                tmin: 0.0,
                tmax: 2.0 * std::f64::consts::PI,
            },
            [0, 0, 204],
        )];
        let out = draw_list(
            &page,
            &curves,
            &[PointAnnot::simple(0, std::f64::consts::FRAC_PI_2)],
            &[],
            &[],
        );
        match &out[..] {
            [AnnotDraw::Point { mm, .. }] => {
                assert!((mm.0 - page.mm_x(0.0)).abs() < 1e-9);
                assert!((mm.1 - page.mm_y(1.0)).abs() < 1e-9);
            }
            other => panic!("annotation inattendue : {other:?}"),
        }
    }

    #[test]
    fn point_particulier_cotes_tangente_normale() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let mut p = PointAnnot::particulier(0, 1.0);
        {
            let s = p.style.as_mut().unwrap();
            s.nom = "A".into();
            s.position = PositionNom::BasDroite;
            s.tangente = true;
            s.normale = true;
        }
        let out = draw_list(&page, &curves, &[p], &[], &[]);
        let [AnnotDraw::PointParticulier {
            mm,
            cotes,
            tangente,
            normale,
            nom,
            ..
        }] = &out[..]
        else {
            panic!("annotation inattendue : {out:?}");
        };
        assert!((mm.0 - page.mm_x(1.0)).abs() < 1e-9);
        assert!((mm.1 - page.mm_y(1.0)).abs() < 1e-9);
        // deux cotes : verticale jusqu'à l'axe Ox, horizontale jusqu'à Oy
        assert_eq!(cotes.len(), 2);
        let verticale = cotes
            .iter()
            .find(|s| (s.x0 - s.x1).abs() < 1e-9 && (s.x0 - mm.0).abs() < 1e-9)
            .expect("cote verticale absente");
        let ys = (
            verticale.y0.min(verticale.y1),
            verticale.y0.max(verticale.y1),
        );
        assert!((ys.0 - page.mm_y(0.0).min(mm.1)).abs() < 1e-9);
        assert!((ys.1 - page.mm_y(0.0).max(mm.1)).abs() < 1e-9);
        let horizontale = cotes
            .iter()
            .find(|s| (s.y0 - s.y1).abs() < 1e-9 && (s.y0 - mm.1).abs() < 1e-9)
            .expect("cote horizontale absente");
        let xs = (
            horizontale.x0.min(horizontale.x1),
            horizontale.x0.max(horizontale.x1),
        );
        assert!((xs.0 - page.mm_x(0.0).min(mm.0)).abs() < 1e-9);
        assert!((xs.1 - page.mm_x(0.0).max(mm.0)).abs() < 1e-9);
        // tangente : pente mathématique 2 → pente écran −2
        let t = tangente.expect("tangente absente");
        let pente_t = (t.y1 - t.y0) / (t.x1 - t.x0);
        assert!((pente_t + 2.0).abs() < 1e-3, "pente tangente = {pente_t}");
        // normale : pente mathématique −1/2 → pente écran +1/2
        let n = normale.expect("normale absente");
        let pente_n = (n.y1 - n.y0) / (n.x1 - n.x0);
        assert!((pente_n - 0.5).abs() < 1e-3, "pente normale = {pente_n}");
        // nom en bas à droite, à droite et sous le point
        let nom = nom.as_ref().expect("nom absent");
        assert_eq!(nom.txt, "A");
        assert_eq!(nom.ancre, Ancre::Start);
        assert!(nom.mm.0 > mm.0 && nom.mm.1 > mm.1);
    }

    #[test]
    fn nom_trois_caracteres_et_position_centrale() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let mut p = PointAnnot::particulier(0, 2.0);
        {
            let s = p.style.as_mut().unwrap();
            s.nom = "ABCD".into();
            s.position = PositionNom::HautGauche;
            s.cote = false;
        }
        let out = draw_list(&page, &curves, &[p.clone()], &[], &[]);
        let [AnnotDraw::PointParticulier {
            mm, nom: Some(nom), ..
        }] = &out[..]
        else {
            panic!("annotation inattendue : {out:?}");
        };
        assert_eq!(nom.txt, "ABC");
        assert_eq!(nom.ancre, Ancre::End);
        assert!(nom.mm.0 < mm.0 && nom.mm.1 < mm.1);

        // position centrale : le nom n'est pas affiché (man. p. 82)
        p.style.as_mut().unwrap().position = PositionNom::Centre;
        let out = draw_list(&page, &curves, &[p], &[], &[]);
        let [AnnotDraw::PointParticulier { nom, .. }] = &out[..] else {
            panic!("annotation inattendue : {out:?}");
        };
        assert!(nom.is_none());
    }

    #[test]
    fn double_fleche_tangente_horizontale() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let mut p = PointAnnot::particulier(0, 0.0);
        {
            let s = p.style.as_mut().unwrap();
            s.nom.clear();
            s.cote = false;
            s.double_fleche = true;
        }
        let out = draw_list(&page, &curves, &[p], &[], &[]);
        let [AnnotDraw::PointParticulier {
            mm,
            fleche: Some(f),
            ..
        }] = &out[..]
        else {
            panic!("annotation inattendue : {out:?}");
        };
        // tangente horizontale en 0 : flèche horizontale centrée
        assert!((f.y0 - mm.1).abs() < 1e-9);
        assert!((f.y1 - mm.1).abs() < 1e-9);
        assert!(((f.x0 + f.x1) / 2.0 - mm.0).abs() < 1e-9);
        assert!(f.tete > 0.5 && f.tete < 5.0);
    }

    #[test]
    fn point_parametrique_tangente_normale() {
        let page = Page::default();
        let curves = vec![Curve::with_kind(
            CurveKind::Parametree {
                xt: "cos(t)".into(),
                yt: "sin(t)".into(),
                tmin: 0.0,
                tmax: 2.0 * std::f64::consts::PI,
            },
            [0, 0, 204],
        )];
        let mut p = PointAnnot::particulier(0, 0.0);
        {
            let s = p.style.as_mut().unwrap();
            s.nom.clear();
            s.cote = false;
            s.tangente = true;
            s.normale = true;
        }
        let out = draw_list(&page, &curves, &[p], &[], &[]);
        let [AnnotDraw::PointParticulier {
            tangente: Some(t),
            normale: Some(n),
            ..
        }] = &out[..]
        else {
            panic!("annotation inattendue : {out:?}");
        };
        // cercle unité en t = 0 : tangente verticale, normale horizontale
        assert!((t.x0 - t.x1).abs() < 1e-6, "tangente non verticale : {t:?}");
        assert!(
            (n.y0 - n.y1).abs() < 1e-6,
            "normale non horizontale : {n:?}"
        );
    }

    #[test]
    fn style_serde_et_anciens_points() {
        // ancienne session : pas de champ style
        let old: PointAnnot = serde_json::from_str(r#"{"curve":0,"x":1.0}"#).unwrap();
        assert!(old.style.is_none());
        // nouveau point : aller-retour complet
        let mut p = PointAnnot::particulier(1, 2.5);
        {
            let s = p.style.as_mut().unwrap();
            s.nom = "M".into();
            s.position = PositionNom::Bas;
            s.police.famille = PoliceFamille::Sans;
            s.police.gras = true;
            s.police.italique = false;
            s.couleur = [128, 0, 0];
            s.tangente = true;
            s.double_fleche = true;
        }
        let txt = serde_json::to_string(&p).unwrap();
        assert!(txt.contains("\"style\""));
        let back: PointAnnot = serde_json::from_str(&txt).unwrap();
        assert_eq!(back, p);
        // les autres caractéristiques ont les valeurs par défaut du manuel
        let s: StylePoint = serde_json::from_str(r#"{"nom":"A"}"#).unwrap();
        assert!(s.cote);
        assert_eq!(s.position, PositionNom::HautDroite);
        assert_eq!(s.police, PoliceNom::default());
    }

    #[test]
    fn point_particulier_sans_rien_n_est_pas_dessine() {
        let page = Page::default();
        let curves = vec![Curve::fonction("x^2", [0, 0, 204])];
        let mut p = PointAnnot::particulier(0, 1.0);
        {
            let s = p.style.as_mut().unwrap();
            s.nom.clear();
            s.cote = false;
        }
        assert!(draw_list(&page, &curves, &[p], &[], &[]).is_empty());
        assert_eq!(points_sur_courbe(&[], 0), 0);
    }
}
