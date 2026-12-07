//! Sine qua non (Rust) — traceur de courbes.
//!
//! Sans argument : interface graphique. `sinequanon export ...` : tracé
//! en ligne de commande (SVG/PNG).

#![forbid(unsafe_code)]

mod annot;
mod app;
mod curve;
mod droite;
mod expr;
mod grid;
mod i18n;
mod ineq;
mod integration;
mod pdf;
mod png;
mod ppk;
mod preferences;
mod render;
mod schema;
mod session;
mod simu;
mod solve;
mod stats;
mod tabgen;
mod tableau;
mod tabval;
mod tex;

use crate::render::CurvePolys;
use annot::{IntegraleAnnot, PointAnnot, PositionNom, StylePoint, TangenteAnnot};
use curve::{apply_style, fonction_defs, Curve, CurveKind, PosP, PALETTE};
use eframe::egui;
use grid::Page;
use i18n::Lang;
use std::path::PathBuf;

const AIDE: &str = "\
Sine qua non (Rust) — traceur de courbes

UTILISATION
  sinequanon                  Ouvre l'interface graphique
  sinequanon export ...       Génère un tracé en SVG et/ou PNG
  sinequanon --aide           Affiche cette aide
  sinequanon --version        Affiche le numéro de version

OPTIONS D'EXPORT
  -f, --fonction EXPR         Ajoute y = EXPR (répétable)
  -p, --polaire EXPR          Ajoute r(θ) = EXPR (répétable)
  -c, --param X;Y             Ajoute x = X(t), y = Y(t) (répétable)
      --t-min N --t-max N     Domaine de t/θ (défaut : -2π .. 2π)
  -F, --famille EXPR          Ajoute la famille fp(x) = EXPR (répétable)
      --p-min N --p-max N     Intervalle du paramètre p (défaut : -5 .. 5)
      --p-pas N               Pas du paramètre p (défaut : 1)
      --fam-palette           Couleur différente pour chaque valeur de p
      --fam-valeurs           Affiche la valeur de p sur chaque courbe
      --fam-x EXPR            Abscisse d'affichage de p (défaut : 1)
      --fam-pos POS           Position des valeurs : dessus|sur|dessous
      --point C:x             Point sur la courbe C à l'abscisse x
                              (x peut être une constante calculée : pi/2)
      --point-options SPEC    Point particulier : C:x:nom:position:couleur:options
                              (position haut-gauche…bas-droite ; couleur RRGGBB ;
                              options cote+tangente+normale+fleche, vide = cote)
      --tangente C:x          Tangente à la courbe C en x (fonctions)
      --aire C:a:b            Intégrale hachurée de C entre a et b
      --svg FICHIER           Sortie SVG (défaut : sinequanon.svg)
      --png FICHIER           Sortie PNG
      --px-par-mm N           Résolution du PNG (défaut : 4)
      --largeur-mm N          Largeur de la page (défaut : 170)
      --hauteur-mm N          Hauteur de la page (défaut : 120)
      --origine-x N           Abscisse du centre de la page (défaut : 0)
      --origine-y N           Ordonnée du centre de la page (défaut : 0)
      --unite-mm N            Longueur d'une unité en mm (défaut : 20)
      --log-x --log-y         Échelles logarithmiques

OPTIONS GÉNÉRALES
      --lang fr|en            Langue de l'interface (défaut : fr)

EXEMPLES
  sinequanon export -f \"sin(x)\" -f \"x^2/4-2\" --svg courbe.svg
  sinequanon export -p \"2+cos(theta)\" --png courbe.png
  sinequanon export -c \"cos(t);sin(t)/2\" --t-min -6.28 --t-max 6.28
  sinequanon export -f \"x^2\" --aire 0:1:2 --tangente 0:2 --point 0:1
  sinequanon export -f \"x^2-2\" --point-options 0:1:A:bas-droite:000000:cote+tangente+normale
";

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => gui(lang_de(&args)).map_err(|e| e.to_string()),
        Some("--version" | "-V") => {
            println!("sinequanon {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--aide" | "--help" | "-h" | "aide") => {
            println!("{AIDE}");
            Ok(())
        }
        Some("export") => exporter(&args[1..]),
        Some("--lang") => gui(lang_de(&args)).map_err(|e| e.to_string()),
        Some(other) => Err(format!(
            "commande inconnue « {other} ». Sans argument, l'interface graphique s'ouvre ; voir --aide."
        )),
    }
}

/// Langue demandée par `--lang fr|en` (None sinon).
fn lang_de(args: &[String]) -> Option<Lang> {
    for (i, a) in args.iter().enumerate() {
        if a == "--lang" {
            return match args.get(i + 1).map(String::as_str) {
                Some("fr") => Some(Lang::Fr),
                Some("en") => Some(Lang::En),
                _ => {
                    eprintln!("avertissement : --lang attend fr ou en");
                    None
                }
            };
        }
    }
    None
}

fn gui(lang: Option<Lang>) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1150.0, 780.0])
            .with_min_inner_size([760.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Sine qua non",
        options,
        Box::new(|_cc| Ok(Box::new(app::SqApp::new(lang)) as Box<dyn eframe::App>)),
    )
}

struct Opts {
    fonctions: Vec<String>,
    polaires: Vec<String>,
    params: Vec<(String, String)>,
    familles: Vec<String>,
    tmin: f64,
    tmax: f64,
    /// intervalle et pas du paramètre p des familles (man. p. 26)
    pmin: f64,
    pmax: f64,
    pas: f64,
    /// couleur différente par valeur de p (« choisie par l'ordinateur »)
    fam_palette: bool,
    /// étiquettes des valeurs de p sur les courbes
    fam_valeurs: bool,
    /// abscisse d'affichage des valeurs de p (expression en p)
    fam_x_etiq: String,
    /// position des étiquettes : dessus / sur la courbe / dessous
    fam_pos: PosP,
    points: Vec<(usize, f64)>,
    /// points particuliers complets (v1.10)
    points_style: Vec<PointAnnot>,
    tangentes: Vec<(usize, f64)>,
    aires: Vec<(usize, f64, f64)>,
    /// annotations chargées d'une session JSON
    session_points: Vec<PointAnnot>,
    session_tangentes: Vec<TangenteAnnot>,
    session_integrales: Vec<IntegraleAnnot>,
    svg: Option<String>,
    png: Option<String>,
    bmp: Option<String>,
    gif: Option<String>,
    eps: Option<String>,
    px_par_mm: f64,
    page: Page,
    /// séries statistiques à une variable (v0.4), chargées depuis le
    /// fichier de session
    serie1: Vec<stats::Serie1>,
    /// boîtes à moustaches multiples (v0.4)
    boites: Vec<stats::BoitesMultiples>,
    /// suites numériques (v0.6+)
    suites: Vec<stats::Suite>,
    /// séries statistiques à 2 variables (v0.8+)
    serie2: Vec<stats::Serie2>,
    /// arbres de probabilités (v0.9+)
    arbres: Vec<stats::Arbre>,
    /// simulations statistiques (v1.0+)
    simus: Vec<crate::simu::Simulation>,
    /// objets du schéma (v1.3) : points nommés et Bézier
    schema: Vec<schema::ShObj>,
    /// droites par équation réduite (v1.6)
    droites: Vec<droite::DroiteEq>,
    /// systèmes d'inéquations (v1.6)
    ineqs: Vec<crate::ineq::SystemeIneq>,
    /// tables de valeurs (v1.4+) : liées aux courbes par index
    tables: Vec<tabval::TableValeurs>,
    /// courbes complètes chargées depuis la session (couleurs et
    /// épaisseurs d'origine conservées, comme dans l'interface)
    session_curves: Vec<Curve>,
    /// impression (v1.3) : chemin du PDF à écrire
    pdf: Option<String>,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            fonctions: Vec::new(),
            polaires: Vec::new(),
            params: Vec::new(),
            familles: Vec::new(),
            tmin: -2.0 * std::f64::consts::PI,
            tmax: 2.0 * std::f64::consts::PI,
            pmin: -5.0,
            pmax: 5.0,
            pas: 1.0,
            fam_palette: false,
            fam_valeurs: false,
            fam_x_etiq: "1".into(),
            fam_pos: PosP::default(),
            points: Vec::new(),
            points_style: Vec::new(),
            tangentes: Vec::new(),
            aires: Vec::new(),
            session_points: Vec::new(),
            session_tangentes: Vec::new(),
            session_integrales: Vec::new(),
            svg: None,
            png: None,
            bmp: None,
            gif: None,
            eps: None,
            px_par_mm: 4.0,
            page: Page::default(),
            serie1: Vec::new(),
            boites: Vec::new(),
            suites: Vec::new(),
            serie2: Vec::new(),
            arbres: Vec::new(),
            simus: Vec::new(),
            schema: Vec::new(),
            droites: Vec::new(),
            ineqs: Vec::new(),
            tables: Vec::new(),
            session_curves: Vec::new(),
            pdf: None,
        }
    }
}

/// Analyse « C:x » (courbe, abscisse) utilisé par --point/--tangente.
fn courbe_x(v: &str, option: &str) -> Result<(usize, f64), String> {
    let (c, x) = v
        .split_once(':')
        .ok_or_else(|| format!("{option} attend « C:x », reçu « {v} »"))?;
    let c = c
        .trim()
        .parse::<usize>()
        .map_err(|_| format!("{option} : « {c} » n'est pas un indice de courbe"))?;
    let x = nb(x.trim(), option)?;
    Ok((c, x))
}

/// Analyse « C:a:b » utilisé par --aire.
fn courbe_ab(v: &str, option: &str) -> Result<(usize, f64, f64), String> {
    let (c, reste) = v
        .split_once(':')
        .ok_or_else(|| format!("{option} attend « C:a:b », reçu « {v} »"))?;
    let (a, b) = reste
        .split_once(':')
        .ok_or_else(|| format!("{option} attend « C:a:b », reçu « {v} »"))?;
    let c = c
        .trim()
        .parse::<usize>()
        .map_err(|_| format!("{option} : « {c} » n'est pas un indice de courbe"))?;
    Ok((c, nb(a.trim(), option)?, nb(b.trim(), option)?))
}

/// Analyse « C:x:nom:position:couleur:options » (--point-options).
/// Position : haut-gauche…bas-droite (ou hg…bd) ; couleur RRGGBB ;
/// options séparées par + ou , (cote, tangente, normale, fleche) ;
/// options vides = cote seule (défaut du manuel).
fn point_options(v: &str, option: &str) -> Result<PointAnnot, String> {
    let parts: Vec<&str> = v.split(':').collect();
    if parts.len() != 6 {
        return Err(format!(
            "{option} attend « C:x:nom:position:couleur:options », reçu « {v} »"
        ));
    }
    let courbe = parts[0]
        .trim()
        .parse::<usize>()
        .map_err(|_| format!("{option} : « {} » n'est pas un indice de courbe", parts[0]))?;
    let x = nb(parts[1].trim(), option)?;
    let nom = parts[2].trim();
    if nom.chars().count() > 3 {
        return Err(format!("{option} : le nom « {nom} » dépasse 3 caractères"));
    }
    let pos_txt = parts[3].trim().to_lowercase().replace('_', "-");
    let position = match pos_txt.as_str() {
        "" | "haut-droite" | "hd" | "top-right" => PositionNom::HautDroite,
        "haut-gauche" | "hg" | "top-left" => PositionNom::HautGauche,
        "haut" | "h" | "top" => PositionNom::Haut,
        "gauche" | "g" | "left" => PositionNom::Gauche,
        "centre" | "center" | "c" => PositionNom::Centre,
        "droite" | "d" | "right" => PositionNom::Droite,
        "bas-gauche" | "bg" | "bottom-left" => PositionNom::BasGauche,
        "bas" | "b" | "bottom" => PositionNom::Bas,
        "bas-droite" | "bd" | "bottom-right" => PositionNom::BasDroite,
        autre => {
            return Err(format!(
                "{option} : position « {autre} » inconnue (haut-gauche…bas-droite)"
            ));
        }
    };
    let coul = parts[4].trim();
    let couleur = if coul.is_empty() {
        [0, 0, 0]
    } else {
        let h = coul.trim_start_matches('#');
        let octet = |i: usize| {
            u8::from_str_radix(h.get(i..i + 2).unwrap_or(""), 16)
                .map_err(|_| format!("{option} : couleur « {coul} » invalide (RRGGBB)"))
        };
        [octet(0)?, octet(2)?, octet(4)?]
    };
    let flags = parts[5].trim();
    let mut style = StylePoint {
        abscisse: parts[1].trim().to_string(),
        nom: nom.to_string(),
        position,
        couleur,
        cote: flags.is_empty(),
        ..Default::default()
    };
    if !flags.is_empty() && !matches!(flags.to_lowercase().as_str(), "aucun" | "none" | "-") {
        for f in flags.split(['+', ',', ';', ' ']) {
            match f.trim().to_lowercase().as_str() {
                "" => {}
                "cote" | "cotes" => style.cote = true,
                "tangente" | "t" => style.tangente = true,
                "normale" | "n" => style.normale = true,
                "fleche" | "flèche" | "double-fleche" | "double-flèche" | "f" => {
                    style.double_fleche = true
                }
                autre => {
                    return Err(format!(
                        "{option} : option « {autre} » inconnue (cote, tangente, normale, fleche)"
                    ));
                }
            }
        }
    }
    Ok(PointAnnot {
        curve: courbe,
        x,
        style: Some(style),
    })
}

fn valeur(args: &[String], i: &mut usize, option: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("valeur manquante après {option}"))
}

/// Nombre ou constante calculée (« pi/2 », « sqrt(2) », « 3*pi/4 »).
fn nb(v: &str, option: &str) -> Result<f64, String> {
    let t = v.trim();
    if let Ok(x) = t.parse::<f64>() {
        return Ok(x);
    }
    crate::expr::constante(t)
        .map_err(|e| format!("« {v} » n'est pas un nombre (option {option}) : {e}"))
}

fn exporter(args: &[String]) -> Result<(), String> {
    let mut o = Opts::default();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-f" | "--fonction" => o.fonctions.push(valeur(args, &mut i, a)?),
            "-p" | "--polaire" => o.polaires.push(valeur(args, &mut i, a)?),
            "-c" | "--param" => {
                let v = valeur(args, &mut i, a)?;
                let (xt, yt) = v
                    .split_once(';')
                    .ok_or_else(|| format!("--param attend « X;Y », reçu « {v} »"))?;
                o.params.push((xt.trim().into(), yt.trim().into()));
            }
            "--t-min" => o.tmin = nb(&valeur(args, &mut i, a)?, a)?,
            "--t-max" => o.tmax = nb(&valeur(args, &mut i, a)?, a)?,
            "-F" | "--famille" => o.familles.push(valeur(args, &mut i, a)?),
            "--p-min" => o.pmin = nb(&valeur(args, &mut i, a)?, a)?,
            "--p-max" => o.pmax = nb(&valeur(args, &mut i, a)?, a)?,
            "--p-pas" => o.pas = nb(&valeur(args, &mut i, a)?, a)?,
            "--fam-palette" => o.fam_palette = true,
            "--fam-valeurs" => o.fam_valeurs = true,
            "--fam-x" => o.fam_x_etiq = valeur(args, &mut i, a)?,
            "--fam-pos" => {
                o.fam_pos = match valeur(args, &mut i, a)?.as_str() {
                    "dessus" => PosP::Dessus,
                    "sur" => PosP::Sur,
                    "dessous" => PosP::Dessous,
                    v => return Err(format!("--fam-pos attend dessus|sur|dessous, reçu « {v} »")),
                };
            }
            "--point" => o.points.push(courbe_x(&valeur(args, &mut i, a)?, a)?),
            "--point-options" => o
                .points_style
                .push(point_options(&valeur(args, &mut i, a)?, a)?),
            "--tangente" => o.tangentes.push(courbe_x(&valeur(args, &mut i, a)?, a)?),
            "--aire" => o.aires.push(courbe_ab(&valeur(args, &mut i, a)?, a)?),
            "--lang" => {
                // toléré sur la ligne export (sans effet sur la sortie)
                valeur(args, &mut i, a)?;
            }
            "--session" => {
                // v0.4 : charge page, repère et séries statistiques d'une
                // session JSON
                let chemin = valeur(args, &mut i, a)?;
                let txt = std::fs::read_to_string(&chemin)
                    .map_err(|e| format!("lecture de {chemin} : {e}"))?;
                let s: session::Session = serde_json::from_str(&txt)
                    .map_err(|e| format!("session {chemin} invalide : {e}"))?;
                o.page = s.page;
                // les courbes et annotations de la session sont reprises
                // telles quelles (v1.10 : points particuliers compris)
                o.session_curves = s.curves;
                o.session_points = s.points;
                o.session_tangentes = s.tangentes;
                o.session_integrales = s.integrales;
                o.serie1 = s.stats;
                o.boites = s.boites;
                o.suites = s.suites;
                o.serie2 = s.serie2;
                o.arbres = s.arbres;
                o.simus = s.simus;
                o.schema = s.schema;
                o.droites = s.droites;
                o.ineqs = s.ineqs;
                o.tables = s.tables;
            }
            "--svg" => o.svg = Some(valeur(args, &mut i, a)?),
            "--png" => o.png = Some(valeur(args, &mut i, a)?),
            "--bmp" => o.bmp = Some(valeur(args, &mut i, a)?),
            "--gif" => o.gif = Some(valeur(args, &mut i, a)?),
            "--eps" => o.eps = Some(valeur(args, &mut i, a)?),
            "--pdf" => o.pdf = Some(valeur(args, &mut i, a)?),
            "--px-par-mm" => o.px_par_mm = nb(&valeur(args, &mut i, a)?, a)?,
            "--largeur-mm" => o.page.width_mm = nb(&valeur(args, &mut i, a)?, a)?,
            "--hauteur-mm" => o.page.height_mm = nb(&valeur(args, &mut i, a)?, a)?,
            "--origine-x" => o.page.cx = nb(&valeur(args, &mut i, a)?, a)?,
            "--origine-y" => o.page.cy = nb(&valeur(args, &mut i, a)?, a)?,
            "--unite-mm" => o.page.unit_mm = nb(&valeur(args, &mut i, a)?, a)?,
            "--log-x" => o.page.log_x = true,
            "--log-y" => o.page.log_y = true,
            other => return Err(format!("option inconnue « {other} » (voir --aide)")),
        }
        i += 1;
    }

    let mut curves = o.session_curves;
    for (k, e) in o.fonctions.iter().enumerate() {
        curves.push(Curve::fonction(e.clone(), PALETTE[k % PALETTE.len()]));
    }
    for (k, e) in o.polaires.iter().enumerate() {
        curves.push(Curve::with_kind(
            CurveKind::Polaire {
                r: e.clone(),
                tmin: o.tmin,
                tmax: o.tmax,
            },
            PALETTE[(k + 1) % PALETTE.len()],
        ));
    }
    for (k, (xt, yt)) in o.params.iter().enumerate() {
        curves.push(Curve::with_kind(
            CurveKind::Parametree {
                xt: xt.clone(),
                yt: yt.clone(),
                tmin: o.tmin,
                tmax: o.tmax,
            },
            PALETTE[(k + 2) % PALETTE.len()],
        ));
    }
    for (k, e) in o.familles.iter().enumerate() {
        // famille fp(x) (man. p. 26-27) ; les deux « progressions » ne
        // concernent que l'aperçu de l'interface
        curves.push(Curve::with_kind(
            CurveKind::Famille {
                expr: e.clone(),
                pmin: o.pmin,
                pmax: o.pmax,
                pas: o.pas,
                palette: o.fam_palette,
                valeurs: o.fam_valeurs,
                x_etiq: o.fam_x_etiq.clone(),
                pos: o.fam_pos,
                progression: false,
                progression_fine: false,
            },
            PALETTE[(k + 3) % PALETTE.len()],
        ));
    }
    if curves.is_empty()
        && o.familles.is_empty()
        && o.serie1.is_empty()
        && o.boites.is_empty()
        && o.suites.is_empty()
        && o.serie2.is_empty()
        && o.arbres.is_empty()
        && o.simus.is_empty()
        && o.schema.is_empty()
        && o.droites.iter().all(|d| d.eq.is_empty())
        && o.ineqs.iter().all(|s| s.ineqs.is_empty())
    {
        return Err(
            "aucune courbe ni série statistique : utilisez -f, -p, -c, -F ou --session (voir --aide)"
                .into(),
        );
    }
    // polylignes des courbes (vide pour un export statistique seul)
    let data: Vec<CurvePolys> = if curves.is_empty() {
        Vec::new()
    } else {
        // nombre d'échantillons : assez fin pour le PNG demandé
        let n_fn = match &o.png {
            Some(_) => ((o.page.width_mm * o.px_par_mm).round() as usize).clamp(256, 20000),
            None => 1600,
        };
        let all = fonction_defs(&curves);
        let mut avant: Vec<Option<String>> = Vec::new();
        let mut data = Vec::with_capacity(curves.len());
        for c in &curves {
            // une fonction ne voit que celles qui la précèdent (man. p. 18)
            let env = if matches!(c.kind, CurveKind::Fonction { .. }) {
                &avant
            } else {
                &all
            };
            let tr = curve::sample_trace(c, &o.page, n_fn, 6000, env)?;
            data.push((c.clone(), apply_style(tr, c.style)));
            if let CurveKind::Fonction { expr } = &c.kind {
                avant.push(Some(expr.clone()));
            }
        }
        data
    };

    let mut points = o.session_points;
    points.extend(
        o.points
            .iter()
            .map(|&(curve, x)| PointAnnot::simple(curve, x)),
    );
    points.extend(o.points_style.iter().cloned());
    for i in 0..curves.len() {
        if annot::points_sur_courbe(&points, i) > annot::MAX_POINTS_PAR_COURBE {
            return Err(format!(
                "trop de points sur la courbe {i} : {} au maximum par courbe",
                annot::MAX_POINTS_PAR_COURBE
            ));
        }
    }
    let mut tangentes = o.session_tangentes;
    tangentes.extend(
        o.tangentes
            .iter()
            .map(|&(curve, x)| TangenteAnnot { curve, x }),
    );
    let mut integrales = o.session_integrales;
    integrales.extend(
        o.aires
            .iter()
            .map(|&(curve, a, b)| IntegraleAnnot { curve, a, b }),
    );
    let annots = annot::draw_list(&o.page, &curves, &points, &tangentes, &integrales);

    if let Some(svg) = &o.svg {
        let n = render::write_svg_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            &PathBuf::from(svg),
        )
        .map_err(|e| format!("écriture de {svg} : {e}"))?;
        println!("✔ {svg} écrit ({} octets)", n);
    } else if o.png.is_none() {
        let n = render::write_svg_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            &PathBuf::from("sinequanon.svg"),
        )
        .map_err(|e| format!("écriture de sinequanon.svg : {e}"))?;
        println!("✔ sinequanon.svg écrit ({} octets)", n);
    }
    if let Some(png) = &o.png {
        render::write_png_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            o.px_par_mm,
            &PathBuf::from(png),
        )
        .map_err(|e| format!("écriture de {png} : {e}"))?;
        println!("✔ {png} écrit");
    }
    if let Some(bmp) = &o.bmp {
        render::write_bmp_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            o.px_par_mm,
            &PathBuf::from(bmp),
        )
        .map_err(|e| format!("écriture de {bmp} : {e}"))?;
        println!("✔ {bmp} écrit");
    }
    if let Some(gif) = &o.gif {
        render::write_gif_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            o.px_par_mm,
            &PathBuf::from(gif),
        )
        .map_err(|e| format!("écriture de {gif} : {e}"))?;
        println!("✔ {gif} écrit");
    }
    if let Some(eps) = &o.eps {
        render::write_eps_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            o.px_par_mm,
            &PathBuf::from(eps),
        )
        .map_err(|e| format!("écriture de {eps} : {e}"))?;
        println!("✔ {eps} écrit");
    }
    // impression (v1.3) : PDF A4 posé sous les marges des préférences
    if let Some(pdf) = &o.pdf {
        let prefs =
            preferences::Preferences::charger().unwrap_or_else(preferences::Preferences::standard);
        let (mg, mh) = prefs.marges();
        pdf::write_pdf_file(
            &o.page,
            &data,
            &o.droites,
            &o.ineqs,
            &annots,
            &[],
            &o.serie1,
            &o.boites,
            &o.suites,
            &o.serie2,
            &o.arbres,
            &o.simus,
            &curves,
            &o.tables,
            &o.schema,
            o.px_par_mm,
            mg,
            mh,
            prefs.portrait(),
            &PathBuf::from(pdf),
        )
        .map_err(|e| format!("écriture de {pdf} : {e}"))?;
        println!("✔ {pdf} écrit");
    }
    Ok(())
}
