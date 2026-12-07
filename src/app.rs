//! Interface graphique (egui/eframe) — feuille quadrillée 5 × 5 mm,
//! liste de courbes, repère paramétrable, annotations (points, tangentes,
//! intégrales hachurées) et export SVG/PNG.

use crate::annot::{self, draw_list, AnnotDraw, IntegraleAnnot, PointAnnot, TangenteAnnot};
use crate::curve::{
    apply_style, env_curve, eval_fonction_env, fonction_defs, sample_trace, Curve, CurveKind,
    KindId, PosP, Trace, PALETTE,
};
use crate::droite::{self, DroiteEq};
use crate::grid::Page;
use crate::i18n::{self, Lang};
use crate::ineq::SystemeIneq;
use crate::integration::{encadrement, somme, Methode};
use crate::pdf;
use crate::preferences::{self, Preferences};
use crate::render::{self, CurvePolys};
use crate::schema::{
    Angle, Bezier, CerDef, Cercle, ConDef, Conique, DemiDef, DemiDroite, DirSpec, Directrice,
    DroDef, Droite, EllDef, Ellipse, Extremite, GenreRap, PgnDef, PointSchema, Polygone,
    PresetPoly, Rapporteur, SegDef, Segment, ShObj, TexSchema, TexteSchema, TraitStyle, Vecteur,
    Zone,
};
use crate::session::{self, Session};
use crate::simu::{Graphique, Modele, Simulation};
use crate::solve;
use crate::stats::{
    self, Arbre, BoitesMultiples, BrancheArbre, Donnees, Loi, Piece as PieceStats, Reg, Role,
    Style, Visualiser,
};
use crate::tableau::{self as tab, Piece, Tableau};
use crate::tabval::{self, TableValeurs};
use eframe::egui::{
    self, Align2, Color32, ComboBox, DragValue, FontId, Pos2, Rect, RichText, ScrollArea, Sense,
    Stroke, TextEdit, Ui, Vec2,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Résultat d'échantillonnage d'une courbe : polylignes (mm) ou erreur.
pub type CurveResult = Result<Trace, String>;

/// État de la progression d'une famille fp(x) (man. p. 26, options
/// 1-2) : copie de la courbe au lancement (pour retrouver sa trace
/// dans `poly`) + avancement du dessin.
struct FamilleAnim {
    /// courbe animée (copie au lancement)
    curve: Curve,
    /// nombre de courbes entièrement dessinées
    prochain: usize,
    /// fraction de la courbe courante dessinée (progression fine)
    frac: f32,
    /// progression fine (par tranches de points) ?
    fine: bool,
    /// instant du dernier pas (90 ms par courbe, 25 ms par tranche)
    dernier: Instant,
}

/// Application Sine qua non (Rust).
pub struct SqApp {
    pub page: Page,
    pub curves: Vec<Curve>,
    pub selected: Option<usize>,
    /// langue de l'interface
    pub lang: Lang,
    /// points placés sur les courbes
    pub points: Vec<PointAnnot>,
    /// fenêtre « Caractéristiques du point » ouverte : index du point
    pub point_edit: Option<usize>,
    /// tangentes (fonctions)
    pub tangentes: Vec<TangenteAnnot>,
    /// intégrales hachurées (fonctions)
    pub integrales: Vec<IntegraleAnnot>,
    /// zoom d'affichage (1 = page entière visible)
    pub zoom: f32,
    /// décalage de la page dans le panneau central, en px
    pub view_offset: Vec2,
    /// résolution d'export PNG (px par mm)
    pub px_per_mm: f32,
    pub status: Option<(String, Instant)>,
    pub dirty: bool,
    /// polylignes calculées (mm), alignées sur `curves`
    pub poly: Vec<CurveResult>,
    /// progression d'une famille fp(x) en cours (man. p. 26)
    famille_anim: Option<FamilleAnim>,
    /// annotations prêtes à dessiner (recalculées à chaque frame)
    pub annots: Vec<AnnotDraw>,
    /// tableaux de signes et de variations (v0.3+)
    pub tableaux: Vec<Tableau>,
    /// séries statistiques à une variable (v0.4+)
    pub stats: Vec<crate::stats::Serie1>,
    /// boîtes à moustaches multiples (v0.4+)
    pub boites: Vec<crate::stats::BoitesMultiples>,
    /// suites numériques (v0.6+)
    pub suites: Vec<crate::stats::Suite>,
    /// fenêtre d'édition ouverte : index de la suite
    pub suite_sel: Option<usize>,
    /// séries statistiques à 2 variables (v0.8+)
    pub serie2: Vec<crate::stats::Serie2>,
    /// fenêtre d'édition ouverte : index de la série à 2 variables
    pub serie2_sel: Option<usize>,
    /// arbres de probabilités (v0.9+)
    pub arbres: Vec<Arbre>,
    /// fenêtre d'édition ouverte : index de l'arbre
    pub arbre_sel: Option<usize>,
    /// simulations statistiques (v1.0+)
    pub simus: Vec<Simulation>,
    /// fenêtre d'édition ouverte : index de la simulation
    pub simu_sel: Option<usize>,
    /// fenêtre Calculs (v1.1) ouverte : solveur + extrema
    pub calculs_ouvert: bool,
    /// courbe de gauche du solveur (index d'une Fonction)
    pub calc_f1: Option<usize>,
    /// courbe de droite (Some = Fonction, None = Ox)
    pub calc_f2: Option<usize>,
    /// intervalle d'étude du solveur
    pub calc_a: f64,
    pub calc_b: f64,
    /// marquer les solutions / extrema sur la feuille
    pub calc_marquer: bool,
    /// solutions affichées dans la fenêtre : (x, y)
    pub calc_solutions: Vec<(f64, f64)>,
    /// extrema locaux affichés : (x, y, minimum ?)
    pub calc_extrema: Vec<(f64, f64, bool)>,
    /// marques posées par le solveur sur la feuille (retirées à la
    /// prochaine recherche, comme un recalcul de l'original)
    pub solve_marques: Vec<PointAnnot>,
    /// fenêtre d'édition ouverte : index de la série statistique
    pub stat_sel: Option<usize>,
    /// volet actif de la fenêtre statistique (0..=3)
    pub stat_volet: usize,
    /// fenêtre d'édition ouverte : index du tableau
    pub tab_sel: Option<usize>,
    /// fenêtre de génération depuis une courbe (état)
    pub gen: Option<GenEtat>,
    /// objets du schéma (v1.3) : points nommés, courbes de Bézier
    pub schema: Vec<ShObj>,
    /// fenêtre d'édition ouverte : index du point du schéma
    pub sch_pt_sel: Option<usize>,
    /// fenêtre d'édition ouverte : index de la courbe de Bézier
    pub sch_bez_sel: Option<usize>,
    /// fenêtre d'édition ouverte : index d'un autre objet du schéma
    /// (v1.5), nature courante (tampon des sommets nommés) et tampon
    pub sch_sel: Option<usize>,
    pub sch_ed_obj: Option<usize>,
    pub sch_ed_kind: u8,
    pub sch_ed_txt: String,
    /// préférences (fichier Preferences_sqn.txt)
    pub prefs: Preferences,
    /// fenêtre des préférences ouverte
    pub prefs_ouvert: bool,
    /// édition en cours dans la fenêtre des préférences
    pub pref_edit: Vec<(String, String)>,
    /// tables de valeurs (v1.4+) et fenêtre d'édition ouverte
    pub tables: Vec<tabval::TableValeurs>,
    pub table_sel: Option<usize>,
    /// droites par équation réduite (v1.6) et fenêtre d'édition ouverte
    pub droites: Vec<droite::DroiteEq>,
    pub droite_sel: Option<usize>,
    /// systèmes d'inéquations (v1.6) et fenêtre d'édition ouverte
    pub ineqs: Vec<SystemeIneq>,
    pub ineq_sel: Option<usize>,
    /// fenêtre d'intégration numérique (v1.4+) : bornes, subdivisions,
    /// méthode et dernier résultat (valeur, minorant, majorant)
    pub integ_ouvert: bool,
    pub integ_curve: Option<usize>,
    pub integ_a: f64,
    pub integ_b: f64,
    pub integ_n: usize,
    pub integ_methode: Methode,
    pub integ_init: bool,
    pub integ_res: Option<(f64, f64, f64)>,
}

/// État de la fenêtre « générer un tableau depuis une courbe ».
#[derive(Debug, Clone, Copy)]
pub struct GenEtat {
    /// courbe (type fonction) choisie
    pub curve: usize,
    /// bornes de l'intervalle d'étude
    pub a: f64,
    pub b: f64,
}

impl SqApp {
    pub fn new(lang_flag: Option<Lang>) -> Self {
        let (
            page,
            curves,
            saved_lang,
            points,
            tangentes,
            integrales,
            tableaux,
            stats,
            boites,
            suites,
            serie2,
            arbres,
            simus,
            schema,
            droites,
            ineqs,
            tables,
        ) = match session::load() {
            Some(s) => (
                s.page,
                s.curves,
                Some(s.lang),
                s.points,
                s.tangentes,
                s.integrales,
                s.tableaux,
                s.stats,
                s.boites,
                s.suites,
                s.serie2,
                s.arbres,
                s.simus,
                s.schema,
                s.droites,
                s.ineqs,
                s.tables,
            ),
            None => (
                Page::default(),
                vec![
                    Curve::fonction("sin(x)", PALETTE[0]),
                    Curve::fonction("x^2/4 - 2", PALETTE[1]),
                ],
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
        };
        // le drapeau --lang prime sur la session ; sinon français
        let lang = lang_flag.or(saved_lang).unwrap_or(Lang::Fr);
        let selected = (!curves.is_empty()).then_some(0usize);
        Self {
            page,
            curves,
            selected,
            lang,
            points,
            point_edit: None,
            tangentes,
            integrales,
            zoom: 1.0,
            view_offset: Vec2::ZERO,
            px_per_mm: 4.0,
            status: None,
            dirty: false,
            poly: Vec::new(),
            famille_anim: None,
            annots: Vec::new(),
            tableaux,
            stats,
            boites,
            suites,
            suite_sel: None,
            serie2_sel: None,
            arbre_sel: None,
            serie2,
            arbres,
            simus,
            schema,
            tables,
            droites,
            droite_sel: None,
            ineqs,
            ineq_sel: None,
            simu_sel: None,
            sch_pt_sel: None,
            sch_bez_sel: None,
            sch_sel: None,
            sch_ed_obj: None,
            sch_ed_kind: 0,
            sch_ed_txt: String::new(),
            prefs: Preferences::charger().unwrap_or_else(preferences::Preferences::standard),
            prefs_ouvert: false,
            pref_edit: Vec::new(),
            table_sel: None,
            integ_ouvert: false,
            integ_curve: None,
            integ_a: 0.0,
            integ_b: 0.0,
            integ_n: 10,
            integ_methode: Methode::Gauche,
            integ_init: false,
            integ_res: None,
            calculs_ouvert: false,
            calc_f1: None,
            calc_f2: None,
            calc_a: 0.0,
            calc_b: 0.0,
            calc_marquer: true,
            calc_solutions: Vec::new(),
            calc_extrema: Vec::new(),
            solve_marques: Vec::new(),
            stat_sel: None,
            stat_volet: 0,
            tab_sel: None,
            gen: None,
        }
    }

    fn set_status(&mut self, msg: String) {
        self.status = Some((msg, Instant::now()));
    }

    /// Recalcule toutes les polylignes et les annotations (à chaque frame).
    fn refresh(&mut self, cols: usize) {
        let all = fonction_defs(&self.curves);
        let mut avant: Vec<Option<String>> = Vec::new();
        let mut poly = Vec::with_capacity(self.curves.len());
        for c in &self.curves {
            // une fonction ne voit que celles qui la précèdent (man. p. 18)
            let env = if matches!(c.kind, CurveKind::Fonction { .. }) {
                &avant
            } else {
                &all
            };
            let tr = sample_trace(c, &self.page, cols, 4000, env);
            poly.push(tr.map(|tr| apply_style(tr, c.style)));
            if let CurveKind::Fonction { expr } = &c.kind {
                avant.push(Some(expr.clone()));
            }
        }
        self.poly = poly;
        self.annots = draw_list(
            &self.page,
            &self.curves,
            &self.points,
            &self.tangentes,
            &self.integrales,
        );
    }

    /// Lance (ou relance) la progression d'une famille fp(x) (man.
    /// p. 26, options 1-2) : dessin progressif, une courbe toutes les
    /// 90 ms, ou par tranches de points toutes les 25 ms en mode
    /// détaillé. Sans effet si la courbe visée n'est pas une famille ;
    /// coupe l'animation si c'est la courbe animée dont les deux
    /// options viennent d'être décochées.
    fn lance_anim_famille(&mut self, sel: usize) {
        let Some(c) = self.curves.get(sel) else {
            return;
        };
        if let CurveKind::Famille {
            progression,
            progression_fine,
            ..
        } = &c.kind
        {
            if *progression || *progression_fine {
                self.famille_anim = Some(FamilleAnim {
                    curve: c.clone(),
                    prochain: 0,
                    frac: 0.0,
                    fine: *progression_fine,
                    dernier: Instant::now(),
                });
                return;
            }
        }
        // ni famille ni progression : couper seulement si c'est bien
        // la courbe animée qui vient d'être modifiée
        if let Some(a) = &self.famille_anim {
            if *c == a.curve {
                self.famille_anim = None;
            }
        }
    }

    /// Données prêtes pour l'export (courbes visibles + polylignes valides).
    fn export_data(&self) -> Vec<CurvePolys> {
        self.curves
            .iter()
            .zip(&self.poly)
            .filter_map(|(c, r)| {
                r.as_ref()
                    .ok()
                    .filter(|_| c.visible)
                    .map(|polys| (c.clone(), polys.clone()))
            })
            .collect()
    }

    fn panneau_lateral(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        egui::SidePanel::left("outils")
            .resizable(true)
            .default_width(340.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Sine qua non");
                            ui.small(format!("v{}", env!("CARGO_PKG_VERSION")));
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t.sous_titre).small().weak());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ComboBox::from_label(t.langue)
                                        .selected_text(self.lang.label())
                                        .width(72.0)
                                        .show_ui(ui, |ui| {
                                            for l in Lang::ALL {
                                                if ui
                                                    .selectable_label(self.lang == l, l.label())
                                                    .clicked()
                                                    && self.lang != l
                                                {
                                                    self.lang = l;
                                                    self.dirty = true;
                                                }
                                            }
                                        });
                                },
                            );
                        });
                        ui.separator();
                        self.section_liste(ui);
                        ui.separator();
                        self.section_proprietes(ui);
                        ui.separator();
                        self.section_droites(ui);
                        ui.separator();
                        self.section_ineqs(ui);
                        ui.separator();
                        self.section_annotations(ui);
                        ui.separator();
                        self.section_tableaux(ui);
                        ui.separator();
                        self.section_statistiques(ui);
                        ui.separator();
                        self.section_suites(ui);
                        ui.separator();
                        self.section_serie2(ui);
                        ui.separator();
                        self.section_arbres(ui);
                        ui.separator();
                        self.section_simulations(ui);
                        ui.separator();
                        self.section_schema(ui);
                        ui.separator();
                        self.section_calculs(ui);
                        ui.separator();
                        self.section_outils(ui);
                        ui.separator();
                        self.section_repere(ui);
                        ui.separator();
                        self.section_export(ui);
                    });
            });
    }

    fn section_liste(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.courbes);
            ui.menu_button(t.ajouter, |ui| {
                let n = self.curves.len();
                let color = PALETTE[n % PALETTE.len()];
                if ui.button(t.m_fonction).clicked() {
                    self.curves.push(Curve::fonction("sin(x)", color));
                    self.selected = Some(self.curves.len() - 1);
                    self.dirty = true;
                    ui.close_menu();
                }
                if ui.button(t.m_param).clicked() {
                    self.curves.push(Curve::with_kind(
                        CurveKind::Parametree {
                            xt: "cos(t)".into(),
                            yt: "sin(t)".into(),
                            tmin: -2.0 * std::f64::consts::PI,
                            tmax: 2.0 * std::f64::consts::PI,
                        },
                        color,
                    ));
                    self.selected = Some(self.curves.len() - 1);
                    self.dirty = true;
                    ui.close_menu();
                }
                if ui.button(t.m_polaire).clicked() {
                    self.curves.push(Curve::with_kind(
                        CurveKind::Polaire {
                            r: "1+cos(theta)".into(),
                            tmin: -2.0 * std::f64::consts::PI,
                            tmax: 2.0 * std::f64::consts::PI,
                        },
                        color,
                    ));
                    self.selected = Some(self.curves.len() - 1);
                    self.dirty = true;
                    ui.close_menu();
                }
            });
            if ui.button(t.vider).clicked() {
                self.curves.clear();
                self.selected = None;
                self.dirty = true;
            }
        });
        let labels = self.labels_courbes();
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, lbl) in labels.iter().enumerate() {
            let curve = &self.curves[i];
            let err = matches!(self.poly.get(i), Some(Err(_)));
            ui.horizontal(|ui| {
                let [r, g, b] = curve.color;
                let swatch = Color32::from_rgb(r, g, b);
                let vis_text = if curve.visible { "◉" } else { "○" };
                if ui
                    .add(
                        egui::Label::new(RichText::new(vis_text).color(swatch).size(16.0))
                            .sense(Sense::click()),
                    )
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                let label = RichText::new(lbl).small();
                let label = if curve.visible { label } else { label.weak() };
                let label = if err {
                    label.color(Color32::RED)
                } else {
                    label
                };
                if ui
                    .add(egui::Label::new(label).sense(Sense::click()))
                    .clicked()
                {
                    self.selected = Some(i);
                }
                if ui.small_button("✕").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(c) = self.curves.get_mut(i) {
                c.visible = !c.visible;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.curves.remove(i);
            let _ = self.poly.remove(i);
            self.selected = self.selected.and_then(|s| match s.cmp(&i) {
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(s - 1),
                std::cmp::Ordering::Less => Some(s),
            });
            self.dirty = true;
        }
    }

    fn section_proprietes(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.proprietes);
        let Some(sel) = self.selected else {
            ui.label(RichText::new(t.aucune).weak().small());
            return;
        };
        let Some(curve) = self.curves.get_mut(sel) else {
            self.selected = None;
            return;
        };

        // relancer la progression de la famille après modification
        let mut relancer = false;
        // nature
        let kind_id = curve.kind.kind_id();
        ComboBox::from_label(t.nature)
            .selected_text(match kind_id {
                KindId::Fonction => t.l_fonction,
                KindId::Parametree => t.l_param,
                KindId::Polaire => t.l_polaire,
                KindId::Derivee => t.l_derivee,
                KindId::Primitive => t.l_primitive,
                KindId::Ppk => t.l_ppk,
                KindId::Famille => t.l_famille,
            })
            .show_ui(ui, |ui| {
                for (id, name) in [
                    (KindId::Fonction, t.l_fonction),
                    (KindId::Parametree, t.l_param),
                    (KindId::Polaire, t.l_polaire),
                    (KindId::Derivee, t.l_derivee),
                    (KindId::Primitive, t.l_primitive),
                    (KindId::Ppk, t.l_ppk),
                    (KindId::Famille, t.l_famille),
                ] {
                    if ui.selectable_label(kind_id == id, name).clicked() && kind_id != id {
                        curve.kind = curve.kind.convert(id);
                        self.dirty = true;
                    }
                }
            });

        // expressions
        match &mut curve.kind {
            CurveKind::Fonction { expr } => {
                ui.horizontal(|ui| {
                    ui.label("y =");
                    if ui
                        .add(TextEdit::singleline(expr).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Parametree { xt, yt, tmin, tmax } => {
                ui.horizontal(|ui| {
                    ui.label("x(t) =");
                    if ui
                        .add(TextEdit::singleline(xt).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("y(t) =");
                    if ui
                        .add(TextEdit::singleline(yt).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.t_de);
                    if ui.add(DragValue::new(tmin).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                    ui.label(t.a);
                    if ui.add(DragValue::new(tmax).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Polaire { r, tmin, tmax } => {
                ui.horizontal(|ui| {
                    ui.label("r(θ) =");
                    if ui
                        .add(TextEdit::singleline(r).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.theta_de);
                    if ui.add(DragValue::new(tmin).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                    ui.label(t.a);
                    if ui.add(DragValue::new(tmax).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Derivee { expr } => {
                // courbe de f′ : f saisie in extenso (man. p. 19)
                ui.horizontal(|ui| {
                    ui.label("f(x) =");
                    if ui
                        .add(TextEdit::singleline(expr).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Primitive { expr, x0, y0 } => {
                // primitive passant par (x0 ; y0) (man. p. 19)
                ui.horizontal(|ui| {
                    ui.label("f(x) =");
                    if ui
                        .add(TextEdit::singleline(expr).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.passe_par);
                    if ui.add(DragValue::new(x0).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                    if ui.add(DragValue::new(y0).speed(0.1)).changed() {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Ppk { pts, lissage } => {
                // courbe point par point (man. p. 22-24) : table des
                // points (20 max), pente vide = interpolation auto ;
                // lissage Catmull-Rom 0..=200, défaut 50
                ui.add_space(2.0);
                ScrollArea::vertical()
                    .id_salt("ppk-pts")
                    .max_height(ui.available_height() - ui.spacing().interact_size.y * 3.5)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.small(t.pts_x);
                            ui.add_space(46.0);
                            ui.small(t.pts_y);
                            ui.add_space(46.0);
                            ui.small(t.pts_pente);
                        });
                        ui.separator();
                        let n_avant = pts.len();
                        let mut suppr: Option<usize> = None;
                        for (i, p) in pts.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("{:>2}", i + 1));
                                if ui.add(DragValue::new(&mut p.x).speed(0.1)).changed() {
                                    self.dirty = true;
                                }
                                if ui.add(DragValue::new(&mut p.y).speed(0.1)).changed() {
                                    self.dirty = true;
                                }
                                let resp =
                                    ui.add(TextEdit::singleline(&mut p.pente).desired_width(52.0));
                                if resp.changed() {
                                    self.dirty = true;
                                }
                                if ui.small_button("🗑").clicked() && n_avant > 2 {
                                    suppr = Some(i);
                                }
                            });
                        }
                        if let Some(i) = suppr {
                            pts.remove(i);
                            self.dirty = true;
                        }
                    });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(t.ajouter_pt).clicked() && pts.len() < crate::ppk::MAX_PTS {
                        let (x, y) = if let Some(last) = pts.last() {
                            (last.x + 1.0, last.y)
                        } else {
                            (0.0, 0.0)
                        };
                        pts.push(crate::ppk::PpkPt::nouveau(x, y));
                        self.dirty = true;
                    }
                    if ui.button(t.supprimer_pt).clicked() && pts.len() > 2 {
                        pts.pop();
                        self.dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.lissage);
                    if ui.add(egui::Slider::new(lissage, 0.0..=200.0)).changed() {
                        self.dirty = true;
                    }
                });
            }
            CurveKind::Famille {
                expr,
                pmin,
                pmax,
                pas,
                palette,
                valeurs,
                x_etiq,
                pos,
                progression,
                progression_fine,
            } => {
                // famille fp(x) (man. p. 26-27) : expression avec le
                // paramètre p, intervalle et pas, 4 options ; chaque
                // modification relance la progression si demandée
                ui.horizontal(|ui| {
                    ui.label("fp(x) =");
                    if ui
                        .add(TextEdit::singleline(expr).desired_width(f32::INFINITY))
                        .changed()
                    {
                        self.dirty = true;
                        relancer = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("p de");
                    if ui.add(DragValue::new(pmin).speed(0.1)).changed() {
                        self.dirty = true;
                        relancer = true;
                    }
                    ui.label(t.a);
                    if ui.add(DragValue::new(pmax).speed(0.1)).changed() {
                        self.dirty = true;
                        relancer = true;
                    }
                    ui.label(t.c_fam_pas);
                    if ui.add(DragValue::new(pas).speed(0.05)).changed() {
                        self.dirty = true;
                        relancer = true;
                    }
                });
                if ui.checkbox(palette, t.c_fam_palette).changed() {
                    self.dirty = true;
                    relancer = true;
                }
                if ui.checkbox(valeurs, t.c_fam_valeurs).changed() {
                    self.dirty = true;
                    relancer = true;
                }
                if *valeurs {
                    ui.horizontal(|ui| {
                        ui.label(t.c_fam_x);
                        if ui
                            .add(TextEdit::singleline(x_etiq).desired_width(110.0))
                            .changed()
                        {
                            self.dirty = true;
                            relancer = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(t.c_fam_pos);
                        ComboBox::from_id_salt("fam_pos")
                            .selected_text(match pos {
                                PosP::Dessus => t.c_fam_dessus,
                                PosP::Sur => t.c_fam_sur,
                                PosP::Dessous => t.c_fam_dessous,
                            })
                            .show_ui(ui, |ui| {
                                for (p, lbl) in [
                                    (PosP::Dessus, t.c_fam_dessus),
                                    (PosP::Sur, t.c_fam_sur),
                                    (PosP::Dessous, t.c_fam_dessous),
                                ] {
                                    if ui.selectable_label(*pos == p, lbl).clicked() && *pos != p {
                                        *pos = p;
                                        self.dirty = true;
                                        relancer = true;
                                    }
                                }
                            });
                    });
                }
                if ui.checkbox(progression, t.c_fam_progression).changed() {
                    self.dirty = true;
                    relancer = true;
                }
                if ui.checkbox(progression_fine, t.c_fam_fine).changed() {
                    self.dirty = true;
                    relancer = true;
                }
            }
        }

        // style
        ui.horizontal(|ui| {
            ui.label(t.couleur);
            let old = Color32::from_rgb(curve.color[0], curve.color[1], curve.color[2]);
            let mut c = old;
            ui.color_edit_button_srgba(&mut c);
            if c != old {
                curve.color = [c.r(), c.g(), c.b()];
                self.dirty = true;
                relancer = true;
            }
            ui.label(t.epaisseur);
            if ui
                .add(egui::Slider::new(&mut curve.thickness, 0.5..=6.0))
                .changed()
            {
                self.dirty = true;
                relancer = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(t.style);
            for (st, name) in [
                (crate::curve::LineStyle::Continu, t.continu),
                (crate::curve::LineStyle::Tirets, t.tirets),
                (crate::curve::LineStyle::Pointilles, t.pointilles),
            ] {
                if ui.selectable_label(curve.style == st, name).clicked() && curve.style != st {
                    curve.style = st;
                    self.dirty = true;
                    relancer = true;
                }
            }
        });

        // erreur d'évaluation
        if let Some(Err(msg)) = self.poly.get(sel) {
            ui.label(
                RichText::new(format!("⚠ {msg}"))
                    .small()
                    .color(Color32::RED),
            );
        }

        // (re)lancer la progression de la famille après modification
        // (man. p. 26 : les deux options « progression »)
        if relancer {
            self.lance_anim_famille(sel);
        }
    }

    /// Panneau des droites par équation réduite (man. p. 25) : 10
    /// équations « y = … » ou « x = … », dessin + étiquette, format.
    fn section_droites(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.droites);
            if ui.button(t.ajouter).clicked() && self.droites.len() < 10 {
                let n = self.droites.len();
                self.droites.push(DroiteEq {
                    eq: "y = x".into(),
                    visible: true,
                    afficher_eq: false,
                    color: PALETTE[n % PALETTE.len()],
                    ..Default::default()
                });
                self.droite_sel = Some(self.droites.len() - 1);
                self.dirty = true;
            }
            if ui.button(t.vider).clicked() {
                self.droites.clear();
                self.droite_sel = None;
                self.dirty = true;
            }
        });
        if self.droites.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
            return;
        }
        let mut to_delete: Option<usize> = None;
        for i in 0..self.droites.len() {
            let d = &mut self.droites[i];
            ui.horizontal(|ui| {
                let [r, g, b] = d.color;
                let swatch = Color32::from_rgb(r, g, b);
                let vis_text = if d.visible { "◉" } else { "○" };
                if ui
                    .add(
                        egui::Label::new(RichText::new(vis_text).color(swatch).size(14.0))
                            .sense(Sense::click()),
                    )
                    .clicked()
                {
                    d.visible = !d.visible;
                    self.dirty = true;
                }
                let resp = ui.add(TextEdit::singleline(&mut d.eq).desired_width(168.0));
                if resp.changed() || resp.gained_focus() {
                    if resp.gained_focus() {
                        self.droite_sel = Some(i);
                    }
                    self.dirty = true;
                }
                if ui.small_button("✕").clicked() {
                    to_delete = Some(i);
                }
            });
            // erreur d'analyse sous la ligne saisie
            if !d.eq.trim().is_empty() {
                if let Err(msg) = droite::analyse(&d.eq) {
                    ui.label(
                        RichText::new(format!("⚠ {msg}"))
                            .small()
                            .color(Color32::RED),
                    );
                }
            }
        }
        if let Some(i) = to_delete {
            self.droites.remove(i);
            self.droite_sel = None;
            self.dirty = true;
        }
        // format de la droite sélectionnée (man. p. 25 : couleur,
        // épaisseur 0,1..1, style, case « équation sur la droite »)
        if let Some(sel) = self.droite_sel {
            let Some(d) = self.droites.get_mut(sel) else {
                self.droite_sel = None;
                return;
            };
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t.couleur);
                let old = Color32::from_rgb(d.color[0], d.color[1], d.color[2]);
                let mut c = old;
                ui.color_edit_button_srgba(&mut c);
                if c != old {
                    d.color = [c.r(), c.g(), c.b()];
                    self.dirty = true;
                }
                ui.label(t.epaisseur);
                if ui
                    .add(egui::Slider::new(&mut d.thickness, 0.1..=1.0))
                    .changed()
                {
                    self.dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label(t.style);
                for (st, name) in [
                    (crate::curve::LineStyle::Continu, t.continu),
                    (crate::curve::LineStyle::Tirets, t.tirets),
                    (crate::curve::LineStyle::Pointilles, t.pointilles),
                ] {
                    if ui.selectable_label(d.style == st, name).clicked() && d.style != st {
                        d.style = st;
                        self.dirty = true;
                    }
                }
                if ui.checkbox(&mut d.afficher_eq, t.eq_sur_droite).changed() {
                    self.dirty = true;
                }
            });
        }
    }

    /// Panneau des systèmes d'inéquations (man. p. 80) : 10 systèmes,
    /// 10 inéquations chacun (a, b, c, nature), hachure solution ou
    /// complément, espacement et couleur des hachures.
    fn section_ineqs(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.l_ineqs);
            if ui.button(t.ajouter).clicked() && self.ineqs.len() < 10 {
                self.ineqs.push(SystemeIneq {
                    color: PALETTE[self.ineqs.len() % PALETTE.len()],
                    ..Default::default()
                });
                self.ineq_sel = Some(self.ineqs.len() - 1);
                self.dirty = true;
            }
            if ui.button(t.vider).clicked() {
                self.ineqs.clear();
                self.ineq_sel = None;
                self.dirty = true;
            }
        });
        if self.ineqs.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
            return;
        }
        let mut systeme_efface: Option<usize> = None;
        for (k, sys) in self.ineqs.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                let sel = self.ineq_sel == Some(k);
                let [r, g, b] = sys.color;
                if ui
                    .add(
                        egui::Label::new(
                            RichText::new(if sel { "▣" } else { "▢" })
                                .color(Color32::from_rgb(r, g, b))
                                .size(14.0),
                        )
                        .sense(Sense::click()),
                    )
                    .clicked()
                {
                    self.ineq_sel = Some(k);
                }
                ui.label(
                    RichText::new(format!("S{}", k + 1))
                        .color(Color32::from_rgb(r, g, b))
                        .small(),
                );
                ui.label(RichText::new(format!("{}", sys.ineqs.len())).small().weak());
                if ui.small_button("🗑").clicked() {
                    systeme_efface = Some(k);
                }
            });
        }
        if let Some(k) = systeme_efface {
            self.ineqs.remove(k);
            self.ineq_sel = None;
            self.dirty = true;
        }
        let Some(sel) = self.ineq_sel else { return };
        let Some(sys) = self.ineqs.get_mut(sel) else {
            self.ineq_sel = None;
            return;
        };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button(t.ajouter).clicked() && sys.ineqs.len() < 10 {
                sys.ineqs.push(crate::ineq::Inequation {
                    a: 1.0,
                    b: 1.0,
                    c: 0.0,
                    nature: crate::ineq::Nature::SupEq,
                });
                self.dirty = true;
            }
            if ui.button(t.vider).clicked() {
                sys.ineqs.clear();
                self.dirty = true;
            }
            if ui
                .checkbox(&mut sys.hachure_solution, t.hachure_solution)
                .changed()
            {
                self.dirty = true;
            }
        });
        let mut efface: Option<usize> = None;
        for (i, inq) in sys.ineqs.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!("{:>2}", i + 1));
                if ui.add(DragValue::new(&mut inq.a).speed(0.1)).changed() {
                    self.dirty = true;
                }
                ui.label("x");
                if ui.add(DragValue::new(&mut inq.b).speed(0.1)).changed() {
                    self.dirty = true;
                }
                ui.label("y");
                if ui.add(DragValue::new(&mut inq.c).speed(0.1)).changed() {
                    self.dirty = true;
                }
                for (nat, lab) in [
                    (crate::ineq::Nature::Inf, "<"),
                    (crate::ineq::Nature::Sup, ">"),
                    (crate::ineq::Nature::InfEq, "≤"),
                    (crate::ineq::Nature::SupEq, "≥"),
                ] {
                    if ui.selectable_label(inq.nature == nat, lab).clicked() && inq.nature != nat {
                        inq.nature = nat;
                        self.dirty = true;
                    }
                }
                if ui.small_button("🗑").clicked() {
                    efface = Some(i);
                }
            });
        }
        if let Some(i) = efface {
            sys.ineqs.remove(i);
            self.dirty = true;
        }
        ui.horizontal(|ui| {
            ui.label(t.couleur);
            let old = Color32::from_rgb(sys.color[0], sys.color[1], sys.color[2]);
            let mut c = old;
            ui.color_edit_button_srgba(&mut c);
            if c != old {
                sys.color = [c.r(), c.g(), c.b()];
                self.dirty = true;
            }
            ui.label(t.hachures_espacement);
            if ui
                .add(egui::Slider::new(&mut sys.pas, 1.0..=10.0))
                .changed()
            {
                self.dirty = true;
            }
        });
    }

    /// Panneau des annotations : points, tangentes, intégrales hachurées.
    fn section_annotations(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.annotations);
        let nc = self.curves.len().saturating_sub(1) as i64;

        // --- points ---
        let curve_sel = self.selected.unwrap_or(0);
        let nb_points = annot::points_sur_courbe(&self.points, curve_sel);
        let peut_ajouter = !self.curves.is_empty() && nb_points < annot::MAX_POINTS_PAR_COURBE;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.points).strong().small());
            let rep = ui.add_enabled(peut_ajouter, egui::Button::new(t.aj_point).small());
            if rep.clicked() {
                let mut p = PointAnnot::particulier(curve_sel, 1.0);
                if let Some(s) = p.style.as_mut() {
                    s.abscisse = "1".into();
                }
                self.points.push(p);
                self.point_edit = Some(self.points.len() - 1);
                self.dirty = true;
            }
            if !peut_ajouter {
                rep.on_hover_text(t.pt_max);
            }
            if !self.curves.is_empty() {
                ui.small(format!("{nb_points}/{}", annot::MAX_POINTS_PAR_COURBE));
            }
        });
        // nombre de points par courbe, pour refuser de dépasser la limite
        // de 10 points (man. p. 82) lors d'un changement de courbe
        let compte: Vec<usize> = (0..self.curves.len().max(1))
            .map(|k| annot::points_sur_courbe(&self.points, k))
            .collect();
        let mut del_point: Option<usize> = None;
        let mut open_point: Option<usize> = None;
        for i in 0..self.points.len() {
            let p = &mut self.points[i];
            ui.horizontal(|ui| {
                ui.label(t.courbe);
                let ancienne = p.curve;
                let rep = ui.add(DragValue::new(&mut p.curve).range(0..=nc.max(0)));
                if rep.changed() {
                    let c = p.curve;
                    if c != ancienne
                        && compte.get(c).copied().unwrap_or(0) >= annot::MAX_POINTS_PAR_COURBE
                    {
                        p.curve = ancienne;
                    } else {
                        self.dirty = true;
                    }
                }
                ui.label("x");
                if ui.add(DragValue::new(&mut p.x).speed(0.1)).changed() {
                    if let Some(s) = p.style.as_mut() {
                        s.abscisse = format!("{}", p.x);
                    }
                    self.dirty = true;
                }
                if let Some(style) = &p.style {
                    if !style.nom.trim().is_empty() {
                        ui.small(RichText::new(format!("« {} »", style.nom)).strong());
                    }
                }
                if let Some((ux, uy)) = annot::point_value(&self.curves, p) {
                    ui.small(format!("({ux:.3} ; {uy:.3})"));
                }
                if ui.small_button(t.pt_options).clicked() {
                    let mut st = p.style.take().unwrap_or_default();
                    if st.abscisse.trim().is_empty() {
                        st.abscisse = format!("{}", p.x);
                    }
                    p.style = Some(st);
                    open_point = Some(i);
                    self.dirty = true;
                }
                if ui.small_button("✕").clicked() {
                    del_point = Some(i);
                }
            });
        }
        if let Some(i) = open_point {
            self.point_edit = Some(i);
        }
        if let Some(i) = del_point {
            self.points.remove(i);
            match self.point_edit {
                Some(j) if j == i => self.point_edit = None,
                Some(j) if j > i => self.point_edit = Some(j - 1),
                _ => {}
            }
            self.dirty = true;
        }

        // --- tangentes ---
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.tangentes).strong().small());
            if !self.curves.is_empty() && ui.small_button(t.aj_tangente).clicked() {
                self.tangentes.push(TangenteAnnot {
                    curve: self.selected.unwrap_or(0),
                    x: 1.0,
                });
                self.dirty = true;
            }
        });
        let mut del_tan: Option<usize> = None;
        for i in 0..self.tangentes.len() {
            let tg = &mut self.tangentes[i];
            ui.horizontal(|ui| {
                ui.label(t.courbe);
                ui.add(DragValue::new(&mut tg.curve).range(0..=nc.max(0)));
                ui.label("x");
                if ui.add(DragValue::new(&mut tg.x).speed(0.1)).changed() {
                    self.dirty = true;
                }
                if let Some((d, b)) = annot::tangente_value(&self.curves, tg) {
                    let signe = if b >= 0.0 { "+" } else { "-" };
                    ui.small(format!("y = {d:.3}x {signe} {}", b.abs()));
                }
                if ui.small_button("✕").clicked() {
                    del_tan = Some(i);
                }
            });
        }
        if let Some(i) = del_tan {
            self.tangentes.remove(i);
            self.dirty = true;
        }

        // --- intégrales ---
        ui.horizontal(|ui| {
            ui.label(RichText::new(t.integrales).strong().small());
            if !self.curves.is_empty() && ui.small_button(t.aj_integrale).clicked() {
                self.integrales.push(IntegraleAnnot {
                    curve: self.selected.unwrap_or(0),
                    a: 0.0,
                    b: 2.0,
                });
                self.dirty = true;
            }
        });
        let mut del_int: Option<usize> = None;
        for i in 0..self.integrales.len() {
            let it = &mut self.integrales[i];
            ui.horizontal(|ui| {
                ui.label(t.courbe);
                ui.add(DragValue::new(&mut it.curve).range(0..=nc.max(0)));
                ui.label(t.a);
                if ui.add(DragValue::new(&mut it.a).speed(0.1)).changed() {
                    self.dirty = true;
                }
                ui.label("→");
                if ui.add(DragValue::new(&mut it.b).speed(0.1)).changed() {
                    self.dirty = true;
                }
                if let Some(v) = annot::integrale_value(&self.curves, it) {
                    ui.small(format!("∫ ≈ {v:.4}"));
                }
                if ui.small_button("✕").clicked() {
                    del_int = Some(i);
                }
            });
        }
        if let Some(i) = del_int {
            self.integrales.remove(i);
            self.dirty = true;
        }
    }

    /// Section « Tableaux de signes et de variations » du panneau latéral.
    fn section_tableaux(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.tableaux);
            if ui.button(t.m_tableau).clicked() {
                // modèle : étiquette + 3 colonnes vides, sur 2 rangées
                let row = tab::rangee_vers_code(&tab::Rangee {
                    cases: vec![tab::Case::default(); 3],
                    ..Default::default()
                });
                let code = format!("{row}\n{row}");
                let rows = tab::parse(&code).map(|t| t.rows).unwrap_or_default();
                self.tableaux.push(Tableau {
                    code,
                    rows,
                    ..Default::default()
                });
                self.tab_sel = Some(self.tableaux.len() - 1);
                self.dirty = true;
            }
            if ui.button(t.depuis_courbe).clicked() {
                let fns = self.courbes_fonctions();
                if let Some(first) = fns.first() {
                    let (x0, x1) = self.page.x_range();
                    self.gen = Some(GenEtat {
                        curve: *first,
                        a: x0,
                        b: x1,
                    });
                } else {
                    self.set_status(format!("✖ {}", t.aucune));
                }
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, tabl) in self.tableaux.iter().enumerate() {
            let dess = tabl.dessiner;
            ui.horizontal(|ui| {
                let vis = if dess { "◉" } else { "○" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                if ui
                    .add(
                        egui::Label::new(RichText::new(format!("Tableau {}", i + 1)).small())
                            .sense(Sense::click()),
                    )
                    .clicked()
                {
                    self.tab_sel = Some(i);
                }
                if ui.small_button("✕").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(x) = self.tableaux.get_mut(i) {
                x.dessiner = !x.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.tableaux.remove(i);
            if self.tab_sel == Some(i) {
                self.tab_sel = None;
            }
            self.dirty = true;
        }
    }

    /// Fenêtre d'édition d'un tableau (code, boutons, exemples, couleurs).
    fn fenetre_tableau(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.tab_sel else { return };
        if self.tableaux.get(idx).is_none() {
            self.tab_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(format!("{} — {}", t.tableaux, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(600.0)
            .show(ctx, |ui| {
                let tabl = &mut self.tableaux[idx];
                ui.label(t.code_tableau);
                let re = ui.add(
                    TextEdit::multiline(&mut tabl.code)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(6)
                        .desired_width(560.0),
                );
                if re.changed() {
                    if let Ok(nt) = tab::parse(&tabl.code) {
                        tabl.rows = nt.rows;
                    }
                    self.dirty = true;
                }
                match tab::parse(&tabl.code) {
                    Ok(ta) => {
                        let (w, h) = tab::dimensions(&ta);
                        ui.label(RichText::new(format!("✔ {:.0} × {:.0} mm", w, h)).small());
                    }
                    Err(e) => {
                        ui.label(RichText::new(format!("✖ {e}")).color(Color32::RED).small());
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t.plus_lig).clicked() {
                        let n = tabl.rows.first().map(|r| r.cases.len()).unwrap_or(3).max(2);
                        let row = tab::rangee_vers_code(&tab::Rangee {
                            cases: vec![tab::Case::default(); n],
                            ..Default::default()
                        });
                        let mut c = tabl.code.trim_end().to_string();
                        if !c.is_empty() {
                            c.push('\n');
                        }
                        c.push_str(&row);
                        Self::maj_code(tabl, c);
                        self.dirty = true;
                    }
                    if ui.button(t.moins_lig).clicked() {
                        let c = tabl.code.trim_end().to_string();
                        let c = match c.rfind('\n') {
                            Some(pos) => c[..pos].to_string(),
                            None => String::new(),
                        };
                        Self::maj_code(tabl, c);
                        self.dirty = true;
                    }
                    if ui.button(t.plus_col).clicked() {
                        if let Ok(c) = tab::ajuster_colonnes(&tabl.code, 1) {
                            Self::maj_code(tabl, c);
                            self.dirty = true;
                        }
                    }
                    if ui.button(t.moins_col).clicked() {
                        if let Ok(c) = tab::ajuster_colonnes(&tabl.code, -1) {
                            Self::maj_code(tabl, c);
                            self.dirty = true;
                        }
                    }
                    if ui.button(t.egaliser).clicked() {
                        if let Ok(c) = tab::egaliser(&tabl.code) {
                            Self::maj_code(tabl, c);
                            self.dirty = true;
                        }
                    }
                    if ui.button(t.effacer).clicked() {
                        Self::maj_code(tabl, String::new());
                        self.dirty = true;
                    }
                });
                // insertion de fragments à la fin de la dernière ligne
                ui.horizontal_wrapped(|ui| {
                    ui.label(t.inserer);
                    for (lbl, tok) in [
                        ("+∞", "+\\infty"),
                        ("−∞", "-\\infty"),
                        ("√", "\\sqrt{}"),
                        ("a/b", "\\frac{}{}"),
                        ("‖", "||"),
                        ("|", "|"),
                        ("|0", "|0"),
                        ("↗", "/:>"),
                        ("↘", "\\:>"),
                        ("→", "_:>"),
                        ("//", "//"),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            let mut c = tabl.code.trim_end().to_string();
                            c.push_str(tok);
                            Self::maj_code(tabl, c);
                            self.dirty = true;
                        }
                    }
                });
                // exemples de l'original (Var1..Var8, Sgn, Abs)
                ui.horizontal_wrapped(|ui| {
                    ui.label(t.exemples);
                    for (nom, code) in tab::exemples() {
                        if ui.small_button(nom).clicked() {
                            Self::maj_code(tabl, code.trim().to_string());
                            self.dirty = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.couleur_traits);
                    ui.color_edit_button_srgb(&mut tabl.couleur_traits);
                    ui.label(t.couleur_textes);
                    ui.color_edit_button_srgb(&mut tabl.couleur_textes);
                });
                ui.horizontal(|ui| {
                    ui.label(t.position_t);
                    ui.add(
                        DragValue::new(&mut tabl.x_mm)
                            .range(-50.0..=400.0)
                            .suffix(" x"),
                    );
                    ui.add(
                        DragValue::new(&mut tabl.y_mm)
                            .range(-50.0..=400.0)
                            .suffix(" y"),
                    );
                    ui.checkbox(&mut tabl.dessiner, t.dessiner_t)
                        .changed()
                        .then(|| self.dirty = true);
                });
            });
        if !ouverte {
            self.tab_sel = None;
            self.dirty = true;
        }
    }

    /// Remplace le code d'un tableau et ré-analyse ses rangées.
    fn maj_code(tabl: &mut Tableau, code: String) {
        tabl.code = code;
        if let Ok(nt) = tab::parse(&tabl.code) {
            tabl.rows = nt.rows;
        }
    }

    /// Libellés de la liste : les fonctions portent leur indice fN
    /// (man. p. 18), utilisable dans les expressions des autres courbes.
    fn labels_courbes(&self) -> Vec<String> {
        let mut n = 0;
        self.curves
            .iter()
            .map(|c| match &c.kind {
                CurveKind::Fonction { .. } => {
                    n += 1;
                    format!("f{n} : {}", c.label())
                }
                _ => c.label(),
            })
            .collect()
    }

    /// Indices des courbes de type fonction (évaluables en x).
    fn courbes_fonctions(&self) -> Vec<usize> {
        self.curves
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.kind, CurveKind::Fonction { .. }))
            .map(|(i, _)| i)
            .collect()
    }

    /// Fenêtre « générer un tableau depuis une courbe » : zéros de f′
    /// (bissection), signes, valeurs ; crée un Tableau éditable.
    fn fenetre_genere(&mut self, ctx: &egui::Context) {
        if self.gen.is_none() {
            return;
        }
        let t = i18n::table(self.lang);
        let labels = self.labels_courbes();
        let mut ouverte = true;
        let mut faire: Option<(usize, f64, f64)> = None;
        egui::Window::new(t.depuis_courbe)
            .open(&mut ouverte)
            .resizable(false)
            .show(ctx, |ui| {
                let fns = self.courbes_fonctions();
                if fns.is_empty() {
                    ui.label(RichText::new(t.aucune).weak());
                    return;
                }
                let Some(g) = self.gen.as_mut() else { return };
                if !fns.contains(&g.curve) {
                    g.curve = fns[0];
                }
                ComboBox::from_label(t.courbe_l)
                    .selected_text(&labels[g.curve])
                    .show_ui(ui, |ui| {
                        for i in fns {
                            ui.selectable_value(&mut g.curve, i, &labels[i]);
                        }
                    });
                ui.horizontal(|ui| {
                    ui.label("a :");
                    ui.add(DragValue::new(&mut g.a).speed(0.25));
                    ui.label("b :");
                    ui.add(DragValue::new(&mut g.b).speed(0.25));
                });
                if ui.button(t.generer).clicked() {
                    faire = Some((g.curve, g.a, g.b));
                }
            });
        if let Some((ci, a, b)) = faire {
            let expr = match &self.curves[ci].kind {
                CurveKind::Fonction { expr } => expr.clone(),
                _ => String::new(),
            };
            let env = env_curve(&self.curves, ci);
            match crate::tabgen::genere_env(&expr, a, b, self.lang == Lang::Fr, &env) {
                Ok(code) => {
                    let rows = tab::parse(&code).map(|x| x.rows).unwrap_or_default();
                    self.tableaux.push(Tableau {
                        code,
                        rows,
                        ..Default::default()
                    });
                    self.tab_sel = Some(self.tableaux.len() - 1);
                    self.dirty = true;
                    self.gen = None;
                }
                Err(e) => self.set_status(format!("✖ {e}")),
            }
        }
        if !ouverte {
            self.gen = None;
        }
    }

    /// Section « Suites » du panneau latéral (v0.7) : ajout, liste
    /// cliquant-ouvrant l'éditeur, masquage et suppression.
    fn section_suites(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.suites);
            if ui.button(t.st_aj_suite).clicked() {
                self.suites.push(stats::Suite {
                    titre: format!("Suite {}", self.suites.len() + 1),
                    def: stats::SuiteDef::Lineaire { f: "2x+1".into() },
                    dessiner: true,
                    n0: 0,
                    u0: 0.0,
                });
                self.suite_sel = Some(self.suites.len() - 1);
                self.dirty = true;
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, s) in self.suites.iter().enumerate() {
            let label = if s.titre.is_empty() {
                format!("{} {}", t.suites, i + 1)
            } else {
                s.titre.lines().next().unwrap_or("").to_string()
            };
            ui.horizontal(|ui| {
                let vis = if s.dessiner { "\u{25c9}" } else { "\u{25cb}" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                let caption = match &s.def {
                    stats::SuiteDef::Lineaire { f } => format!("{label} — u_n = {f}"),
                    stats::SuiteDef::Recurrence { f } => format!("{label} — u_(n+1) = {f}"),
                };
                if ui
                    .add(egui::Label::new(RichText::new(caption).small()).sense(Sense::click()))
                    .clicked()
                {
                    self.suite_sel = Some(i);
                }
                if ui.small_button("\u{2715}").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(s) = self.suites.get_mut(i) {
                s.dessiner = !s.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.suites.remove(i);
            self.suite_sel = None;
            self.dirty = true;
        }
        if self.suites.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
        }
    }

    /// Fenêtre d'édition d'une suite (v0.7) : titre, type, formule
    /// (variable x comme l'original, n/u restent acceptés), premier
    /// indice et premier terme u₀.
    fn fenetre_suite(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.suite_sel else { return };
        if self.suites.get(idx).is_none() {
            self.suite_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(format!("{} — {}", t.suites, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                let s = &mut self.suites[idx];
                ui.horizontal(|ui| {
                    ui.label(t.stat_titre);
                    if ui
                        .add(TextEdit::singleline(&mut s.titre).desired_width(200.0))
                        .changed()
                    {
                        *dirty = true;
                    }
                    ui.checkbox(&mut s.dessiner, t.stat_dessiner);
                });
                ui.horizontal(|ui| {
                    ui.label(t.suite_type);
                    if ui
                        .selectable_label(
                            matches!(s.def, stats::SuiteDef::Lineaire { .. }),
                            t.suite_expl,
                        )
                        .clicked()
                        && !matches!(s.def, stats::SuiteDef::Lineaire { .. })
                    {
                        s.def = stats::SuiteDef::Lineaire { f: "2x+1".into() };
                        *dirty = true;
                    }
                    if ui
                        .selectable_label(
                            matches!(s.def, stats::SuiteDef::Recurrence { .. }),
                            t.suite_rec,
                        )
                        .clicked()
                        && !matches!(s.def, stats::SuiteDef::Recurrence { .. })
                    {
                        s.def = stats::SuiteDef::Recurrence { f: "2x+1".into() };
                        *dirty = true;
                    }
                });
                match &mut s.def {
                    stats::SuiteDef::Lineaire { f } | stats::SuiteDef::Recurrence { f } => {
                        ui.horizontal(|ui| {
                            ui.label(t.suite_f);
                            if ui
                                .add(
                                    TextEdit::singleline(f)
                                        .font(egui::TextStyle::Monospace)
                                        .desired_width(180.0),
                                )
                                .changed()
                            {
                                *dirty = true;
                            }
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(t.suite_n0);
                    if ui
                        .add(DragValue::new(&mut s.n0).range(0..=1e9 as usize))
                        .changed()
                    {
                        *dirty = true;
                    }
                    if matches!(s.def, stats::SuiteDef::Recurrence { .. }) {
                        ui.label(t.suite_u0);
                        if ui
                            .add(DragValue::new(&mut s.u0).speed(0.1).range(-1e12..=1e12))
                            .changed()
                        {
                            *dirty = true;
                        }
                    }
                });
            });
        if !ouverte {
            self.suite_sel = None;
        }
    }

    /// Section « Séries 2 variables » (v0.8, module statistiques) :
    /// ajout, liste cliquant-ouvrant l'éditeur, masquage, suppression.
    fn section_serie2(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.serie2);
            if ui.button(t.st2_aj).clicked() {
                self.serie2.push(stats::Serie2 {
                    titre: format!("Serie2 {}", self.serie2.len() + 1),
                    ..Default::default()
                });
                self.serie2_sel = Some(self.serie2.len() - 1);
                self.dirty = true;
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, s) in self.serie2.iter().enumerate() {
            let label = if s.titre.is_empty() {
                format!("{} {}", t.serie2, i + 1)
            } else {
                s.titre.lines().next().unwrap_or("").to_string()
            };
            ui.horizontal(|ui| {
                let vis = if s.dessiner { "\u{25c9}" } else { "\u{25cb}" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                let caption = format!("{label} ({} pt)", s.points.len());
                if ui
                    .add(egui::Label::new(RichText::new(caption).small()).sense(Sense::click()))
                    .clicked()
                {
                    self.serie2_sel = Some(i);
                }
                if ui.small_button("\u{2715}").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(s) = self.serie2.get_mut(i) {
                s.dessiner = !s.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.serie2.remove(i);
            self.serie2_sel = None;
            self.dirty = true;
        }
        if self.serie2.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
        }
    }

    /// Fenêtre d'édition d'une série à 2 variables (v0.8) : tableau des
    /// couples (xᵢ, yᵢ, nᵢ), nature de régression, rôle des variables,
    /// sous-nuage de Mayer, équation affichée, panneau Calculs
    /// (moments pondérés, r corrigé).
    fn fenetre_serie2(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.serie2_sel else { return };
        if self.serie2.get(idx).is_none() {
            self.serie2_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(format!("{} — {}", t.serie2, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(460.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                let s = &mut self.serie2[idx];
                ui.horizontal(|ui| {
                    ui.label(t.stat_titre);
                    let re = ui.add(TextEdit::singleline(&mut s.titre).desired_width(200.0));
                    ui.checkbox(&mut s.dessiner, t.stat_dessiner);
                    if ui.checkbox(&mut s.aff_equation, t.st2_equation).changed() || re.changed() {
                        *dirty = true;
                    }
                });
                // nature de la régression
                let natures = [
                    (Reg::Aucune, t.st2_aucune),
                    (Reg::Lineaire, t.st2_lineaire),
                    (Reg::Logarithmique, t.st2_log),
                    (Reg::Exponentielle, t.st2_expo),
                    (Reg::Puissance, t.st2_puissance),
                    (Reg::Mayer, t.st2_mayer),
                    (Reg::Poly2, t.st2_poly2),
                    (Reg::Poly3, t.st2_poly3),
                    (Reg::Poly4, t.st2_poly4),
                ];
                ui.horizontal(|ui| {
                    ui.label(t.st2_nature);
                    ComboBox::from_id_salt("nature-reg2")
                        .selected_text(natures[s.reg as usize].1)
                        .show_ui(ui, |ui| {
                            for (r, label) in natures {
                                if ui.selectable_label(s.reg == r, label).clicked() {
                                    s.reg = r;
                                    *dirty = true;
                                }
                            }
                        });
                    ui.label(t.st2_role);
                    if ui
                        .selectable_label(s.role == Role::YenX, t.st2_yenx)
                        .clicked()
                        && s.role != Role::YenX
                    {
                        s.role = Role::YenX;
                        *dirty = true;
                    }
                    if ui
                        .selectable_label(s.role == Role::XenY, t.st2_xeny)
                        .clicked()
                        && s.role != Role::XenY
                    {
                        s.role = Role::XenY;
                        *dirty = true;
                    }
                });
                // sous-nuage de Mayer
                if s.reg == Reg::Mayer {
                    let m = s.points.len().max(2);
                    ui.horizontal(|ui| {
                        ui.label(t.st2_mayer_k);
                        if ui
                            .add(DragValue::new(&mut s.mayer_k).range(1..=m.saturating_sub(1)))
                            .changed()
                        {
                            *dirty = true;
                        }
                    });
                }
                // tableau des couples (xᵢ, yᵢ, nᵢ)
                egui::Grid::new("serie2-pts").striped(true).show(ui, |ui| {
                    ui.strong(t.st2_x);
                    ui.strong(t.st2_y);
                    ui.strong(t.st2_n);
                    ui.label("");
                    ui.end_row();
                    let mut to_remove: Option<usize> = None;
                    for (i, pt) in s.points.iter_mut().enumerate() {
                        if ui
                            .add(DragValue::new(&mut pt.x).speed(1.0).range(-1e12..=1e12))
                            .changed()
                        {
                            *dirty = true;
                        }
                        if ui
                            .add(DragValue::new(&mut pt.y).speed(1.0).range(-1e12..=1e12))
                            .changed()
                        {
                            *dirty = true;
                        }
                        if ui
                            .add(DragValue::new(&mut pt.n).speed(1.0).range(0.0..=1e12))
                            .changed()
                        {
                            *dirty = true;
                        }
                        if ui.small_button("\u{2715}").clicked() {
                            to_remove = Some(i);
                        }
                        ui.end_row();
                    }
                    if let Some(i) = to_remove {
                        s.points.remove(i);
                        *dirty = true;
                    }
                });
                if ui.button(t.st_aj_ligne).clicked() {
                    s.points.push(stats::Couple {
                        x: 0.0,
                        y: 0.0,
                        n: 1.0,
                    });
                    *dirty = true;
                }
                ui.separator();
                // panneau Calculs (moments pondérés, r, équation)
                ui.strong(t.stat_calculs);
                match s.moments() {
                    Some(mom) => {
                        egui::Grid::new("calculs-s2").num_columns(2).show(ui, |ui| {
                            let mut rows = vec![
                                (t.st_n, mom.n),
                                ("x\u{203e}", mom.mx),
                                ("y\u{203e}", mom.my),
                                ("\u{3c3}x", mom.sx),
                                ("\u{3c3}y", mom.sy),
                                (t.st2_cov, mom.cov),
                            ];
                            // r linéaire, sur les variables x et y (le
                            // rôle permuté n'intervient pas, manuel p. 54)
                            if let Some(r) = s.correlation() {
                                rows.push((t.st2_r, r));
                            }
                            for (lbl, val) in rows {
                                ui.label(lbl);
                                ui.label(RichText::new(stats::num(val)).strong());
                                ui.end_row();
                            }
                        });
                        if let Some(aj) = s.ajuste() {
                            let eq = aj.equation();
                            let eq = if s.role == Role::XenY {
                                eq.replacen('y', "x", 1)
                            } else {
                                eq
                            };
                            ui.label(RichText::new(eq).strong());
                            // corrélation corrigée des couples transformés
                            // (sans signification pour les polynômes > 1)
                            if let Some(r) = s.r_corrige() {
                                ui.label(format!("{} = {}", t.st2_r_corr, stats::num(r)));
                            }
                        }
                    }
                    None => {
                        ui.weak(t.st_aucun_calcul);
                    }
                }
            });
        if !ouverte {
            self.serie2_sel = None;
        }
    }

    /// Section « Arbres de probabilités » (v0.9, module statistiques) :
    /// ajout (exemple du manuel si vide), liste cliquant-ouvrant
    /// l'éditeur, masquage, suppression.
    fn section_arbres(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.arbres);
            if ui.button(t.m_arbre).clicked() {
                if self.arbres.is_empty() {
                    // exemple du manuel comme contenu par défaut
                    self.arbres.push(stats::exemple_arbre());
                } else {
                    self.arbres.push(Arbre::default());
                }
                self.arbre_sel = Some(self.arbres.len() - 1);
                self.dirty = true;
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, a) in self.arbres.iter().enumerate() {
            let label = if a.titre.is_empty() {
                format!("{} {}", t.arbres, i + 1)
            } else {
                a.titre.lines().next().unwrap_or("").to_string()
            };
            ui.horizontal(|ui| {
                let vis = if a.dessiner { "\u{25c9}" } else { "\u{25cb}" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                let caption = format!("{label} ({} b)", a.branches.len());
                if ui
                    .add(egui::Label::new(RichText::new(caption).small()).sense(Sense::click()))
                    .clicked()
                {
                    self.arbre_sel = Some(i);
                }
                if ui.small_button("\u{2715}").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(a) = self.arbres.get_mut(i) {
                a.dessiner = !a.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.arbres.remove(i);
            self.arbre_sel = None;
            self.dirty = true;
        }
        if self.arbres.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
        }
    }

    /// Liste des simulations statistiques (v1.0) dans le panneau latéral.
    fn section_simulations(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.simulations);
            if ui.button(t.m_simu).clicked() {
                self.simus.push(Simulation::default());
                self.simu_sel = Some(self.simus.len() - 1);
                self.dirty = true;
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, s) in self.simus.iter().enumerate() {
            let label = if s.titre.is_empty() {
                format!("{} {}", t.simulations, i + 1)
            } else {
                s.titre.lines().next().unwrap_or("").to_string()
            };
            ui.horizontal(|ui| {
                let vis = if s.dessiner { "\u{25c9}" } else { "\u{25cb}" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                let caption = format!("{label} ({} × {})", s.taille, s.nombre);
                if ui
                    .add(egui::Label::new(RichText::new(caption).small()).sense(Sense::click()))
                    .clicked()
                {
                    self.simu_sel = Some(i);
                }
                if ui.small_button("\u{2715}").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(s) = self.simus.get_mut(i) {
                s.dessiner = !s.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.simus.remove(i);
            self.simu_sel = None;
            self.dirty = true;
        }
        if self.simus.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
        }
    }

    /// Fenêtre d'édition d'une simulation statistique (v1.0) : modèle et
    /// réglages de la loi, graphique, taille / nombre / classes, courbe
    /// théorique, intervalle de fluctuation (Bernoulli) ; bouton Lancer
    /// (nouvelle graine + échelle automatique du repère, comme l'original)
    /// et paramètres de l'ensemble des tirages.
    fn fenetre_simulation(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.simu_sel else {
            return;
        };
        if self.simus.get(idx).is_none() {
            self.simu_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(format!("{} — {}", t.simulations, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                let sim = &mut self.simus[idx];
                // titre + visibilité
                ui.horizontal(|ui| {
                    ui.label(t.stat_titre);
                    let re = ui.add(TextEdit::singleline(&mut sim.titre).desired_width(200.0));
                    ui.checkbox(&mut sim.dessiner, t.stat_dessiner);
                    if re.changed() {
                        *dirty = true;
                    }
                });
                // modèle de tirage
                let idx_mod = match sim.modele {
                    Modele::UniformeDiscrete { .. } => 0,
                    Modele::UniformeContinue { .. } => 1,
                    Modele::Bernoulli { .. } => 2,
                    Modele::Binomiale { .. } => 3,
                    Modele::Geometrique { .. } => 4,
                    Modele::Poisson { .. } => 5,
                    Modele::Normale { .. } => 6,
                };
                let modes = [
                    t.sim_uni_disc,
                    t.sim_uni_cont,
                    t.sim_bernoulli,
                    t.sim_binomiale,
                    t.sim_geometrique,
                    t.sim_poisson,
                    t.sim_normale,
                ];
                ComboBox::from_label(t.sim_modele)
                    .selected_text(modes[idx_mod])
                    .show_ui(ui, |ui| {
                        for (j, l) in modes.iter().enumerate() {
                            if ui.selectable_label(j == idx_mod, *l).clicked() && j != idx_mod {
                                sim.modele = match j {
                                    0 => Modele::UniformeDiscrete { min: 1, max: 6 },
                                    1 => Modele::UniformeContinue { min: 0.0, max: 1.0 },
                                    2 => Modele::Bernoulli { p: 0.5 },
                                    3 => Modele::Binomiale { n: 10, p: 0.5 },
                                    4 => Modele::Geometrique { p: 1.0 / 6.0 },
                                    5 => Modele::Poisson { lambda: 4.0 },
                                    _ => Modele::Normale {
                                        mu: 0.0,
                                        sigma: 1.0,
                                    },
                                };
                                *dirty = true;
                            }
                        }
                    });
                // réglages propres à chaque loi
                match &mut sim.modele {
                    Modele::UniformeDiscrete { min, max } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_min);
                            if ui.add(DragValue::new(min).speed(1)).changed() {
                                *dirty = true;
                            }
                            ui.label(t.sim_max);
                            if ui.add(DragValue::new(max).speed(1)).changed() {
                                *dirty = true;
                            }
                        });
                    }
                    Modele::UniformeContinue { min, max } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_min);
                            if ui.add(DragValue::new(min).speed(0.1)).changed() {
                                *dirty = true;
                            }
                            ui.label(t.sim_max);
                            if ui.add(DragValue::new(max).speed(0.1)).changed() {
                                *dirty = true;
                            }
                        });
                    }
                    Modele::Bernoulli { p } | Modele::Geometrique { p } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_p);
                            if ui
                                .add(DragValue::new(p).speed(0.01).range(0.0..=1.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                        });
                    }
                    Modele::Binomiale { n, p } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_n);
                            if ui
                                .add(DragValue::new(n).speed(1).range(1..=10_000))
                                .changed()
                            {
                                *dirty = true;
                            }
                            ui.label(t.sim_p);
                            if ui
                                .add(DragValue::new(p).speed(0.01).range(0.0..=1.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                        });
                    }
                    Modele::Poisson { lambda } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_lambda);
                            if ui
                                .add(DragValue::new(lambda).speed(0.1).range(0.01..=1_000.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                        });
                    }
                    Modele::Normale { mu, sigma } => {
                        ui.horizontal(|ui| {
                            ui.label(t.sim_mu);
                            if ui.add(DragValue::new(mu).speed(0.1)).changed() {
                                *dirty = true;
                            }
                            ui.label(t.sim_sigma);
                            if ui
                                .add(DragValue::new(sigma).speed(0.05).range(0.01..=10_000.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                        });
                    }
                }
                // taille, nombre d'échantillons, classes
                ui.horizontal(|ui| {
                    ui.label(t.sim_taille);
                    if ui.add(DragValue::new(&mut sim.taille).speed(1)).changed() {
                        *dirty = true;
                    }
                    ui.label(t.sim_nombre);
                    if ui.add(DragValue::new(&mut sim.nombre).speed(1)).changed() {
                        *dirty = true;
                    }
                    ui.label(t.sim_classes);
                    if ui.add(DragValue::new(&mut sim.classes).speed(1)).changed() {
                        *dirty = true;
                    }
                });
                // graphique
                let idx_g = match sim.graphique {
                    Graphique::Points => 0,
                    Graphique::Histogrammes => 1,
                    Graphique::HistogrammeEnsemble => 2,
                    Graphique::Boites => 3,
                };
                let graphs = [t.g_points, t.g_histogrammes, t.g_ensemble, t.g_boites];
                ComboBox::from_label(t.sim_graphique)
                    .selected_text(graphs[idx_g])
                    .show_ui(ui, |ui| {
                        for (j, l) in graphs.iter().enumerate() {
                            if ui.selectable_label(j == idx_g, *l).clicked() && j != idx_g {
                                sim.graphique = match j {
                                    0 => Graphique::Points,
                                    1 => Graphique::Histogrammes,
                                    2 => Graphique::HistogrammeEnsemble,
                                    _ => Graphique::Boites,
                                };
                                *dirty = true;
                            }
                        }
                    });
                // habillages
                if ui
                    .checkbox(&mut sim.courbe_theorique, t.sim_theorique)
                    .changed()
                {
                    *dirty = true;
                }
                if matches!(sim.modele, Modele::Bernoulli { .. })
                    && ui
                        .checkbox(&mut sim.aff_fluctuation, t.sim_fluctuation)
                        .changed()
                {
                    *dirty = true;
                }
                // Lancer : nouvelle graine (horloge) + échelle automatique
                if ui.button(t.sim_lancer).clicked() {
                    sim.graine = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| (d.as_nanos() as u64).max(1))
                        .unwrap_or(1);
                    let tir = sim.tirages();
                    let ((x0, x1), (y0, y1)) = sim.plages(&tir);
                    let dx = (x1 - x0).abs().max(1e-9);
                    self.page.cx = (x0 + x1) / 2.0;
                    self.page.unit_mm = ((self.page.width_mm - 10.0) / dx).max(1e-6);
                    if y0.is_finite() && y1.is_finite() {
                        let dy = (y1 - y0).abs().max(1e-9);
                        self.page.cy = (y0 + y1) / 2.0;
                        self.page.unit_y_mm = Some(((self.page.height_mm - 10.0) / dy).max(1e-6));
                    }
                    *dirty = true;
                }
                // grille générale : calculs sur l'ensemble des tirages
                if let Some(pa) = sim.params_ensemble(&sim.tirages()) {
                    ui.separator();
                    ui.strong(t.sim_ensemble);
                    ui.label(format!("{} {:.0}", t.st_n, pa.n));
                    ui.label(format!("{} {:.2}", t.st_moyenne, pa.moyenne));
                    ui.label(format!("{} {:.2}", t.st_sigma, pa.sigma));
                    ui.label(format!("{} {:.2}", t.st_min, pa.minimum));
                    ui.label(format!("{} {:.2}", t.st_max, pa.maximum));
                }
            });
    }

    /// Bouton « Calculs » du panneau latéral (v1.1) : solveur
    /// approché du menu Calculs de l'original (man. p. 95).
    fn section_calculs(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.calculs);
        if ui.button(t.calc_resoudre).clicked() {
            if !self.calculs_ouvert {
                self.calculs_ouvert = true;
                if self.calc_f1.is_none() {
                    self.calc_f1 = self
                        .curves
                        .iter()
                        .position(|c| matches!(c.kind, CurveKind::Fonction { .. }));
                    self.calc_f2 = None;
                    let (x0, x1) = self.page.x_range();
                    self.calc_a = x0;
                    self.calc_b = x1;
                }
            } else {
                self.calculs_ouvert = false;
            }
        }
        if ui.button(t.calc_integration).clicked() {
            self.integ_ouvert = !self.integ_ouvert;
            if self.integ_ouvert {
                if !self.integ_init {
                    let (x0, x1) = self.page.x_range();
                    self.integ_a = x0;
                    self.integ_b = x1;
                    self.integ_init = true;
                }
                if self.integ_curve.is_none() {
                    self.integ_curve = self
                        .curves
                        .iter()
                        .position(|c| matches!(c.kind, CurveKind::Fonction { .. }));
                }
                self.integ_res = None;
            }
        }
        if ui.button(t.calc_table).clicked() {
            if self.tables.is_empty() {
                self.tables.push(TableValeurs {
                    courbe: self
                        .curves
                        .iter()
                        .position(|c| {
                            matches!(
                                c.kind,
                                CurveKind::Fonction { .. } | CurveKind::Parametree { .. }
                            )
                        })
                        .unwrap_or(0),
                    auto: true,
                    x0: -3.0,
                    pas: 0.5,
                    depart: 0,
                    fractions: false,
                    dessiner: true,
                    x_mm: 80.0,
                    y_mm: 8.0,
                    ..Default::default()
                });
            }
            self.table_sel = Some(0);
        }
    }

    /// Fenêtre « Résoudre une équation » (v1.1) : deux fonctions ou Ox,
    /// intervalle d'étude, recherche approchée des solutions (balayage +
    /// dichotomie) et des extrema locaux, marquage sur la feuille.
    fn fenetre_calculs(&mut self, ctx: &egui::Context) {
        if !self.calculs_ouvert {
            return;
        }
        let t = i18n::table(self.lang);
        let labels = self.labels_courbes();
        // les 10 fonctions de l'original : le solveur n'agit que sur elles
        let fns: Vec<(usize, String)> = self
            .curves
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.kind, CurveKind::Fonction { .. }))
            .map(|(i, c)| {
                let e = match &c.kind {
                    CurveKind::Fonction { expr } => expr.clone(),
                    _ => String::new(),
                };
                (i, e)
            })
            .collect();
        if fns.is_empty() {
            let mut ouverte = true;
            egui::Window::new(t.calculs)
                .open(&mut ouverte)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(RichText::new(t.calc_aucune_fonction).weak());
                });
            if !ouverte {
                self.calculs_ouvert = false;
            }
            return;
        }
        let mut ouverte = true;
        egui::Window::new(t.calc_resoudre)
            .open(&mut ouverte)
            .resizable(true)
            .default_width(400.0)
            .show(ctx, |ui| {
                if self.calc_f1.is_none() {
                    self.calc_f1 = Some(fns[0].0);
                }
                if self.calc_f2 == self.calc_f1 && self.calc_f2.is_some() {
                    // la courbe de droite ne peut pas être celle de gauche
                    self.calc_f2 = None;
                }
                let idx1 = self.calc_f1.unwrap_or(0);
                // choix de la fonction f
                let ex1 = fns
                    .iter()
                    .find(|(i, _)| *i == idx1)
                    .map(|(_, e)| e.clone())
                    .unwrap_or_default();
                ComboBox::from_label(t.calc_f)
                    .selected_text(labels[idx1].clone())
                    .show_ui(ui, |ui| {
                        for (i, _) in &fns {
                            if ui.selectable_label(*i == idx1, &labels[*i]).clicked() && *i != idx1
                            {
                                self.calc_f1 = Some(*i);
                            }
                        }
                    });
                // choix de g (une autre fonction, ou Ox)
                let lb2 = match self.calc_f2 {
                    None => t.calc_contre_ox.to_string(),
                    Some(i) => labels.get(i).cloned().unwrap_or_default(),
                };
                ComboBox::from_label(t.calc_contre)
                    .selected_text(lb2)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(self.calc_f2.is_none(), t.calc_contre_ox)
                            .clicked()
                            && self.calc_f2.is_some()
                        {
                            self.calc_f2 = None;
                        }
                        for (i, _) in &fns {
                            if *i == idx1 {
                                continue;
                            }
                            if ui
                                .selectable_label(self.calc_f2 == Some(*i), &labels[*i])
                                .clicked()
                                && self.calc_f2 != Some(*i)
                            {
                                self.calc_f2 = Some(*i);
                            }
                        }
                    });
                // intervalle d'étude
                ui.horizontal(|ui| {
                    ui.label(t.calc_intervalle);
                    ui.add(DragValue::new(&mut self.calc_a).speed(0.5));
                    ui.label(t.calc_to);
                    ui.add(DragValue::new(&mut self.calc_b).speed(0.5));
                });
                if ui
                    .checkbox(&mut self.calc_marquer, t.calc_marquer)
                    .changed()
                {
                    // (les marques ne changent qu'à la prochaine recherche)
                }
                // recherche des solutions et des extrema
                if ui.button(t.calc_rechercher).clicked() {
                    let ex2 = match self.calc_f2 {
                        None => String::new(),
                        Some(i) => fns
                            .iter()
                            .find(|(j, _)| *j == i)
                            .map(|(_, e)| e.clone())
                            .unwrap_or_default(),
                    };
                    let (a, b) = (self.calc_a.min(self.calc_b), self.calc_a.max(self.calc_b));
                    let n = (((b - a).abs() * 400.0).max(4000.0) as usize).min(200_000);
                    let env1 = env_curve(&self.curves, idx1);
                    let f1v = |x: f64| eval_fonction_env(&ex1, x, &env1).unwrap_or(f64::NAN);
                    self.calc_solutions = match self.calc_f2 {
                        None => solve::zeros(&f1v, a, b, n),
                        Some(i2) => {
                            let env2 = env_curve(&self.curves, i2);
                            let f2v =
                                |x: f64| eval_fonction_env(&ex2, x, &env2).unwrap_or(f64::NAN);
                            solve::resolue(&f1v, &f2v, a, b, n)
                        }
                    }
                    .into_iter()
                    .map(|x| (x, f1v(x)))
                    .collect();
                    self.calc_extrema = solve::extrema(&f1v, a, b, n);
                    // marques sur la feuille (l'« interprétation graphique »)
                    let old = std::mem::take(&mut self.solve_marques);
                    self.points.retain(|p| !old.contains(p));
                    if self.calc_marquer {
                        for &(x, _) in &self.calc_solutions {
                            let m = PointAnnot::simple(idx1, x);
                            self.solve_marques.push(m.clone());
                            self.points.push(m);
                        }
                        for &(x, _, _) in &self.calc_extrema {
                            let m = PointAnnot::simple(idx1, x);
                            if !self.solve_marques.contains(&m) {
                                self.solve_marques.push(m.clone());
                                self.points.push(m);
                            }
                        }
                    }
                    self.dirty = true;
                }
                // affichage des valeurs approchées
                egui::ScrollArea::vertical()
                    .max_height(180.0)
                    .show(ui, |ui| {
                        ui.separator();
                        ui.strong(t.calc_solutions);
                        if self.calc_solutions.is_empty() {
                            ui.label(RichText::new(t.calc_sol_aucune).weak().small());
                        }
                        for &(x, y) in &self.calc_solutions {
                            ui.label(format!("x ≈ {x:.4} ; y ≈ {y:.4}"));
                        }
                        ui.strong(t.calc_extrema_t);
                        if self.calc_extrema.is_empty() {
                            ui.label(RichText::new(t.calc_extrema_aucun).weak().small());
                        }
                        for &(x, y, min) in &self.calc_extrema {
                            let lbl = if min { t.calc_min } else { t.calc_max };
                            ui.label(format!("{lbl} : x ≈ {x:.4} ; y ≈ {y:.4}"));
                        }
                    });
            });
        if !ouverte {
            self.calculs_ouvert = false;
        }
    }

    /// Fenêtre d'édition d'un arbre de probabilités (v0.9) : table des
    /// branches (code, nom, probabilité — préfixe « & » = barre), Ω,
    /// « sans grille », couleur, épaisseur ; aperçu du niveau.
    fn fenetre_arbre(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.arbre_sel else {
            return;
        };
        if self.arbres.get(idx).is_none() {
            self.arbre_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(format!("{} — {}", t.arbres, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                let a = &mut self.arbres[idx];
                ui.horizontal(|ui| {
                    ui.label(t.stat_titre);
                    let re = ui.add(TextEdit::singleline(&mut a.titre).desired_width(200.0));
                    ui.checkbox(&mut a.dessiner, t.stat_dessiner);
                    if ui.checkbox(&mut a.omega, t.arb_omega).changed()
                        || ui.checkbox(&mut a.sans_grille, t.arb_sans_grille).changed()
                        || re.changed()
                    {
                        *dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.couleur);
                    if ui.color_edit_button_srgb(&mut a.couleur).changed() {
                        *dirty = true;
                    }
                    ui.label(t.arb_epaisseur);
                    if ui
                        .add(
                            DragValue::new(&mut a.epaisseur)
                                .speed(0.05)
                                .range(0.2..=4.0),
                        )
                        .changed()
                    {
                        *dirty = true;
                    }
                });
                ui.separator();
                egui::Grid::new("arbre-branches")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.strong(t.arb_code);
                        ui.strong(t.arb_nom);
                        ui.strong(t.arb_pro);
                        ui.label("");
                        ui.end_row();
                        let mut to_remove: Option<usize> = None;
                        for (i, b) in a.branches.iter_mut().enumerate() {
                            if ui
                                .add(DragValue::new(&mut b.code).speed(1).range(1..=9999))
                                .changed()
                            {
                                *dirty = true;
                            }
                            if ui
                                .add(TextEdit::singleline(&mut b.nom).desired_width(80.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                            if ui
                                .add(TextEdit::singleline(&mut b.proba).desired_width(50.0))
                                .changed()
                            {
                                *dirty = true;
                            }
                            if ui.small_button("\u{2715}").clicked() {
                                to_remove = Some(i);
                            }
                            ui.end_row();
                        }
                        if let Some(i) = to_remove {
                            a.branches.remove(i);
                            *dirty = true;
                        }
                    });
                ui.horizontal(|ui| {
                    if ui.button(t.st_aj_ligne).clicked() {
                        a.branches.push(BrancheArbre {
                            code: a.branches.iter().map(|b| b.code + 10).max().unwrap_or(1),
                            nom: String::new(),
                            proba: String::new(),
                        });
                        *dirty = true;
                    }
                    if ui.button(t.arb_exemple).clicked() {
                        *a = stats::exemple_arbre();
                        *dirty = true;
                    }
                });
                // aperçu : niveau et feuilles reconnus par l'analyseur
                if !a.branches.is_empty() {
                    ui.weak(format!(
                        "{} : {}, {} : {}",
                        t.arb_niveaux,
                        a.niveaux(),
                        t.arb_terminaux,
                        a.terminaux().len()
                    ));
                }
            });
        if !ouverte {
            self.arbre_sel = None;
        }
    }

    fn section_schema(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.schema_t);
            if ui.button(t.sch_m_point).clicked() {
                self.schema.push(ShObj::Pt(PointSchema::default()));
                self.sch_pt_sel = Some(self.schema.len() - 1);
                self.dirty = true;
            }
            if ui.button(t.sch_m_bezier).clicked() {
                self.schema.push(ShObj::Bez(Bezier::default()));
                self.sch_bez_sel = Some(self.schema.len() - 1);
                self.dirty = true;
            }
        });
        // v1.5 : les autres outils du Schéma (man. p. 30-41) ; v1.6 :
        // les coniques et les expressions LaTeX
        let outils: [OutilSch; 13] = [
            (t.sch_m_segment, || ShObj::Seg(Segment::default())),
            (t.sch_m_vect, || ShObj::Vec(Vecteur::default())),
            (t.sch_m_droite, || ShObj::Dro(Droite::default())),
            (t.sch_m_demi, || ShObj::Demi(DemiDroite::default())),
            (t.sch_m_cercle, || ShObj::Cer(Cercle::default())),
            (t.sch_m_ellipse, || ShObj::Ell(Ellipse::default())),
            (t.sch_m_poly, || ShObj::Pgn(Polygone::default())),
            (t.sch_m_angle, || ShObj::Ang(Angle::default())),
            (t.sch_m_zone, || ShObj::Zon(Zone::default())),
            (t.sch_m_txt, || ShObj::Txt(TexteSchema::default())),
            (t.sch_m_conique, || ShObj::Con(Conique::default())),
            (t.sch_m_latex, || ShObj::Tex(TexSchema::default())),
            (t.sch_m_rapporteur, || ShObj::Rap(Rapporteur::default())),
        ];
        ui.horizontal_wrapped(|ui| {
            for (lbl, mk) in outils {
                if ui.button(lbl).clicked() {
                    self.schema.push(mk());
                    self.sch_sel = Some(self.schema.len() - 1);
                    self.dirty = true;
                }
            }
        });
        let vide = |s: &str| {
            if s.is_empty() {
                "…".to_string()
            } else {
                s.to_string()
            }
        };
        let verr = |s: &str| format!("({})", if s.is_empty() { "…" } else { s });
        let nom_nature = |n| match n {
            PresetPoly::Isocele => t.sch_nat_isocele,
            PresetPoly::Equilateral => t.sch_nat_equi,
            PresetPoly::RectEnA => t.sch_nat_recten,
            PresetPoly::Carre => t.sch_nat_carre,
            PresetPoly::Rectangle => t.sch_nat_recta,
            PresetPoly::Losange => t.sch_nat_losange,
            PresetPoly::Pentagone => t.sch_nat_penta,
            PresetPoly::Hexagone => t.sch_nat_hexa,
            PresetPoly::Octogone => t.sch_nat_octa,
        };
        let mut to_delete: Option<usize> = None;
        let mut jumper_point: Option<usize> = None;
        let mut jumper_bez: Option<usize> = None;
        let mut jumper_ed: Option<usize> = None;
        for (i, o) in self.schema.iter().enumerate() {
            let label = match o {
                ShObj::Pt(pt) => {
                    let nom = if pt.nom.is_empty() {
                        format!("{}", i + 1)
                    } else {
                        pt.nom.clone()
                    };
                    format!("{} {}  ({:.1} ; {:.1})", t.sch_m_point, nom, pt.x, pt.y)
                }
                ShObj::Bez(b) => format!(
                    "{} {} → {}",
                    t.sch_m_bezier,
                    if b.a.is_empty() { "…" } else { b.a.as_str() },
                    if b.d.is_empty() { "…" } else { b.d.as_str() }
                ),
                ShObj::Seg(s) => match &s.def {
                    SegDef::DeuxPoints { a, b } => {
                        format!("{} {} — {}", t.sch_m_segment, vide(a), vide(b))
                    }
                    SegDef::Mediane { tri, de } => {
                        format!("{} — {} S{}", t.sch_m_segment, tri.join("·"), de + 1)
                    }
                    SegDef::Hauteur { tri, de } => {
                        format!("{} — {} S{}", t.sch_m_segment, tri.join("·"), de + 1)
                    }
                },
                ShObj::Vec(v) => format!(
                    "{} {} → {}",
                    t.sch_m_vect,
                    vide(&v.depart),
                    if v.vers.is_empty() {
                        format!("({};{})", v.u, v.v)
                    } else {
                        vide(&v.vers)
                    }
                ),
                ShObj::Dro(d) => format!(
                    "{} {}",
                    t.sch_m_droite,
                    if d.nom.is_empty() {
                        "(D)"
                    } else {
                        d.nom.as_str()
                    }
                ),
                ShObj::Demi(d) => {
                    format!("{} [{}", t.sch_m_demi, vide(&d.origine))
                }
                ShObj::Cer(c) => format!(
                    "{} — {}",
                    t.sch_m_cercle,
                    match &c.def {
                        CerDef::CentreRayon { c, .. } => vide(c),
                        CerDef::CentrePoint { c, .. } => vide(c),
                        CerDef::Diametral { a, b } => format!("{}{}", verr(a), verr(b)),
                    }
                ),
                ShObj::Ell(e) => format!(
                    "{} — {}",
                    t.sch_m_ellipse,
                    match &e.def {
                        EllDef::CentreAxes { c, .. } => vide(c),
                        EllDef::Rectangle { a, b } => format!("{}{}", verr(a), verr(b)),
                    }
                ),
                ShObj::Pgn(g) => format!(
                    "{} — {}",
                    t.sch_m_poly,
                    match &g.def {
                        PgnDef::Noms { sommets } => sommets.join("·"),
                        PgnDef::Regulier { a, b, n } => {
                            format!("{}{} n={}", vide(a), verr(b), n)
                        }
                        PgnDef::Parallelogramme { a, .. } => vide(a),
                        PgnDef::Predefini { a, b, h, nature } =>
                            format!("{}{}{} h={}", nom_nature(*nature), vide(a), verr(b), h),
                    }
                ),
                ShObj::Ang(a) => format!("{} — {}", t.sch_m_angle, vide(&a.sommet)),
                ShObj::Zon(z) => format!("{} — {}", t.sch_m_zone, z.sommets.join("·")),
                ShObj::Txt(tx) => {
                    let aff: String = tx.texte.chars().take(14).collect();
                    format!("{} «{}»", t.sch_m_txt, aff)
                }
                ShObj::Con(c) => format!(
                    "{} {}",
                    t.sch_m_conique,
                    match &c.def {
                        ConDef::FoyerDirectrice { foyer, e, .. } => {
                            format!("{} e={:.2}", vide(foyer), e)
                        }
                        ConDef::Cartesienne { a, b, c, d, e, f } => {
                            format!("a={} b={} c={} d={} e={} f={}", a, b, c, d, e, f)
                        }
                    }
                ),
                ShObj::Rap(r) => {
                    let g = if r.genre == GenreRap::Lycee {
                        t.sch_rap_lycee
                    } else {
                        t.sch_rap_college
                    };
                    format!(
                        "{} — {} ⌀{:.0} mm",
                        t.sch_m_rapporteur,
                        g,
                        r.rayon.clamp(40.0, 100.0)
                    )
                }
                ShObj::Tex(x) => {
                    let aff: String = x.code.chars().take(18).collect();
                    format!("{} «{}»", t.sch_m_latex, aff)
                }
            };
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Label::new(RichText::new(label).small()).sense(Sense::click()))
                    .clicked()
                {
                    match o {
                        ShObj::Pt(_) => jumper_point = Some(i),
                        ShObj::Bez(_) => jumper_bez = Some(i),
                        _ => jumper_ed = Some(i),
                    }
                }
                if ui.small_button("\u{2715}").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = jumper_point {
            self.sch_pt_sel = Some(i);
        }
        if let Some(i) = jumper_bez {
            self.sch_bez_sel = Some(i);
        }
        if let Some(i) = jumper_ed {
            self.sch_sel = Some(i);
        }
        if let Some(i) = to_delete {
            self.schema.remove(i);
            self.sch_pt_sel = None;
            self.sch_bez_sel = None;
            self.sch_sel = None;
            self.sch_ed_obj = None;
            self.dirty = true;
        }
        if self.schema.is_empty() {
            ui.label(RichText::new(t.aucune).weak().small());
        }
    }

    /// Outils (v1.3) : Préférences (fichier standard du manuel) et
    /// « Nouveau dessin » (page des préférences, dessin vierge).
    fn section_outils(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.outils);
        ui.horizontal(|ui| {
            if ui.button(t.pref_t).clicked() {
                self.prefs_ouvert = true;
                if self.pref_edit.is_empty() {
                    self.pref_edit = self.prefs.reglage_pages();
                }
            }
            if ui.button(t.pref_nouveau).clicked() {
                self.nouveau_dessin();
            }
        });
    }

    /// « Nouveau dessin » (man. p. 278) : le repère vient des
    /// préférences, tout le reste du dessin est vidé.
    fn nouveau_dessin(&mut self) {
        self.page = self.prefs.page_par_defaut();
        self.curves.clear();
        self.selected = None;
        self.poly.clear();
        self.annots.clear();
        self.points.clear();
        self.tangentes.clear();
        self.integrales.clear();
        self.tableaux.clear();
        self.stats.clear();
        self.boites.clear();
        self.suites.clear();
        self.serie2.clear();
        self.arbres.clear();
        self.simus.clear();
        self.schema.clear();
        self.sch_pt_sel = None;
        self.sch_bez_sel = None;
        self.sch_sel = None;
        self.sch_ed_obj = None;
        self.tables.clear();
        self.table_sel = None;
        self.calc_solutions.clear();
        self.calc_extrema.clear();
        self.dirty = true;
    }

    /// Fenêtre « Caractéristiques du point » (man. p. 82-84) : abscisse,
    /// nom (3 caractères), police, position, 16 couleurs, cotes,
    /// tangente, normale et double flèche tangente.
    fn fenetre_point(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.point_edit else {
            return;
        };
        if idx >= self.points.len() {
            self.point_edit = None;
            return;
        }
        let labels = self.labels_courbes();
        let compte: Vec<usize> = (0..self.curves.len().max(1))
            .map(|k| annot::points_sur_courbe(&self.points, k))
            .collect();
        let mut ouverte = true;
        let mut fermer = false;
        let mut limite = false;
        egui::Window::new(t.pt_carac)
            .open(&mut ouverte)
            .resizable(false)
            .show(ctx, |ui| {
                let p = &mut self.points[idx];
                if p.style.is_none() {
                    p.style = Some(annot::StylePoint::default());
                }
                if p.style.as_ref().unwrap().abscisse.trim().is_empty() {
                    p.style.as_mut().unwrap().abscisse = format!("{}", p.x);
                }
                let s = p.style.as_mut().unwrap();
                let mut maj = false;

                ui.horizontal(|ui| {
                    ui.label(t.courbe);
                    let mut courbe = p.curve as i64;
                    let texte = labels
                        .get(p.curve)
                        .cloned()
                        .unwrap_or_else(|| format!("{}", p.curve + 1));
                    ComboBox::from_id_salt("pt_curve")
                        .selected_text(texte)
                        .show_ui(ui, |ui| {
                            for (k, l) in labels.iter().enumerate() {
                                ui.selectable_value(&mut courbe, k as i64, l);
                            }
                        });
                    if courbe >= 0 && courbe as usize != p.curve {
                        let c = courbe as usize;
                        if compte.get(c).copied().unwrap_or(0) >= annot::MAX_POINTS_PAR_COURBE {
                            limite = true;
                        } else {
                            p.curve = c;
                            maj = true;
                        }
                    }
                });
                if limite {
                    ui.small(RichText::new(t.pt_max).color(Color32::from_rgb(180, 0, 0)));
                }

                // abscisse : constante calculée acceptée (man. p. 82)
                ui.horizontal(|ui| {
                    ui.label(t.pt_abscisse);
                    let rep = ui.add(TextEdit::singleline(&mut s.abscisse).desired_width(110.0));
                    if rep.changed() {
                        if let Ok(v) = crate::expr::constante(&s.abscisse) {
                            p.x = v;
                            maj = true;
                        }
                    }
                    if let Err(e) = crate::expr::constante(&s.abscisse) {
                        ui.small(RichText::new("⚠").color(Color32::from_rgb(180, 0, 0)))
                            .on_hover_text(e);
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(t.pt_nom);
                    maj |= ui
                        .add(
                            TextEdit::singleline(&mut s.nom)
                                .desired_width(72.0)
                                .char_limit(3),
                        )
                        .changed();
                });

                ui.horizontal(|ui| {
                    ui.label(t.pt_police);
                    ComboBox::from_id_salt("pt_font")
                        .selected_text(libelle_police(t, s.police.famille))
                        .show_ui(ui, |ui| {
                            for f in [
                                annot::PoliceFamille::Serif,
                                annot::PoliceFamille::Sans,
                                annot::PoliceFamille::Mono,
                            ] {
                                maj |= ui
                                    .selectable_value(
                                        &mut s.police.famille,
                                        f,
                                        libelle_police(t, f),
                                    )
                                    .changed();
                            }
                        });
                    ui.label(t.sch_taille);
                    maj |= ui
                        .add(
                            DragValue::new(&mut s.police.taille)
                                .range(1.0..=12.0)
                                .speed(0.1)
                                .suffix(" mm"),
                        )
                        .changed();
                });
                ui.horizontal(|ui| {
                    maj |= ui.checkbox(&mut s.police.gras, t.sch_gras).changed();
                    maj |= ui
                        .checkbox(&mut s.police.italique, t.sch_italique)
                        .changed();
                    ui.label(t.pt_couleur_nom);
                    let mut c = Color32::from_rgb(
                        s.police.couleur[0],
                        s.police.couleur[1],
                        s.police.couleur[2],
                    );
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        s.police.couleur = [c.r(), c.g(), c.b()];
                        maj = true;
                    }
                });

                ui.label(t.pt_position);
                const GRILLE: [[annot::PositionNom; 3]; 3] = [
                    [
                        annot::PositionNom::HautGauche,
                        annot::PositionNom::Haut,
                        annot::PositionNom::HautDroite,
                    ],
                    [
                        annot::PositionNom::Gauche,
                        annot::PositionNom::Centre,
                        annot::PositionNom::Droite,
                    ],
                    [
                        annot::PositionNom::BasGauche,
                        annot::PositionNom::Bas,
                        annot::PositionNom::BasDroite,
                    ],
                ];
                const SYMBOLES: [[&str; 3]; 3] =
                    [["↖", "↑", "↗"], ["←", "·", "→"], ["↙", "↓", "↘"]];
                for (ligne, symboles) in GRILLE.iter().zip(SYMBOLES.iter()) {
                    ui.horizontal(|ui| {
                        for (pos, sym) in ligne.iter().zip(symboles.iter()) {
                            if ui
                                .add(
                                    egui::Button::new(*sym)
                                        .min_size(Vec2::splat(26.0))
                                        .selected(s.position == *pos),
                                )
                                .on_hover_text(libelle_position(t, *pos))
                                .clicked()
                            {
                                s.position = *pos;
                                maj = true;
                            }
                        }
                    });
                }
                ui.small(libelle_position(t, s.position));

                ui.label(t.pt_couleur_traits);
                for range in [0..8, 8..16] {
                    ui.horizontal(|ui| {
                        for c in &annot::PALETTE_POINT[range] {
                            let col = Color32::from_rgb(c[0], c[1], c[2]);
                            let (rect, rep) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                            ui.painter().rect_filled(rect, 2.0, col);
                            if s.couleur == *c {
                                ui.painter().rect_stroke(
                                    rect,
                                    2.0,
                                    Stroke::new(2.0_f32, Color32::WHITE),
                                );
                                ui.painter().rect_stroke(
                                    rect.expand(1.0),
                                    2.0,
                                    Stroke::new(1.0_f32, Color32::BLACK),
                                );
                            }
                            if rep.clicked() {
                                s.couleur = *c;
                                maj = true;
                            }
                        }
                    });
                }

                maj |= ui.checkbox(&mut s.cote, t.pt_cote).changed();
                maj |= ui.checkbox(&mut s.tangente, t.pt_tangente).changed();
                maj |= ui.checkbox(&mut s.normale, t.pt_normale).changed();
                maj |= ui.checkbox(&mut s.double_fleche, t.pt_fleche).changed();

                if let Some((ux, uy)) = annot::point_value(&self.curves, p) {
                    ui.separator();
                    ui.small(format!("({ux:.4} ; {uy:.4})"));
                }
                ui.horizontal(|ui| {
                    if ui.button(t.pt_fermer).clicked() {
                        fermer = true;
                    }
                });
                if maj {
                    self.dirty = true;
                }
            });
        if fermer {
            ouverte = false;
        }
        if !ouverte {
            self.point_edit = None;
        }
    }

    fn fenetre_point_schema(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.sch_pt_sel else {
            return;
        };
        if self.schema.get(idx).is_none() || !matches!(&self.schema[idx], ShObj::Pt(_)) {
            self.sch_pt_sel = None;
            return;
        }
        let titre = match &self.schema[idx] {
            ShObj::Pt(pt) if !pt.nom.is_empty() => pt.nom.clone(),
            _ => format!("{} {}", t.sch_m_point, idx + 1),
        };
        let mut ouverte = true;
        egui::Window::new(format!("{titre} — {}", t.sch_point_de))
            .open(&mut ouverte)
            .resizable(false)
            .show(ctx, |ui| {
                let Some(ShObj::Pt(pt)) = self.schema.get_mut(idx) else {
                    return;
                };
                let mut maj = false;
                ui.horizontal(|ui| {
                    ui.label(t.sch_nom);
                    ui.add(TextEdit::singleline(&mut pt.nom).desired_width(64.0));
                    // renommer ne casse rien ici : les Bézier cite le nom
                });
                ui.horizontal(|ui| {
                    ui.label(t.sch_x);
                    maj |= ui.add(DragValue::new(&mut pt.x).speed(0.1)).changed();
                    ui.label(t.sch_y);
                    maj |= ui.add(DragValue::new(&mut pt.y).speed(0.1)).changed();
                });
                if maj {
                    self.dirty = true;
                }
            });
        if !ouverte {
            self.sch_pt_sel = None;
        }
    }

    /// Fenêtre d'une Bézier (man. p. 38) : les 4 points de contrôle
    /// sont choisis parmi les points déjà définis, tangentes (AB)
    /// en A et (CD) en D.
    fn fenetre_bezier(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.sch_bez_sel else {
            return;
        };
        if self.schema.get(idx).is_none() || !matches!(&self.schema[idx], ShObj::Bez(_)) {
            self.sch_bez_sel = None;
            return;
        }
        // points nommés définis AVANT la courbe (l'original exige qu'ils
        // soient définis avant la courbe de Bézier)
        let noms: Vec<String> = self.schema[..idx]
            .iter()
            .filter_map(|o| match o {
                ShObj::Pt(pt) => Some(pt.nom.clone()),
                _ => None,
            })
            .collect();
        let mut ouverte = true;
        egui::Window::new(t.sch_bez_de)
            .open(&mut ouverte)
            .resizable(false)
            .show(ctx, |ui| {
                if noms.len() < 4 {
                    ui.label(RichText::new(t.sch_quatre).weak().small());
                }
                let Some(ShObj::Bez(b)) = self.schema.get_mut(idx) else {
                    return;
                };
                let mut maj = false;
                for (no, lbl) in [(0, "A →"), (1, "B ·"), (2, "C ·"), (3, "→ D")] {
                    ui.horizontal(|ui| {
                        ui.label(lbl);
                        let courant = match no {
                            0 => b.a.clone(),
                            1 => b.b.clone(),
                            2 => b.c.clone(),
                            _ => b.d.clone(),
                        };
                        let affiche = if courant.is_empty() {
                            "—".to_string()
                        } else {
                            courant.clone()
                        };
                        ComboBox::from_id_salt(format!("bez{no}"))
                            .selected_text(affiche)
                            .show_ui(ui, |ui| {
                                for n in &noms {
                                    let sel = courant == *n;
                                    if ui.selectable_label(sel, n).clicked() {
                                        match no {
                                            0 => b.a = n.clone(),
                                            1 => b.b = n.clone(),
                                            2 => b.c = n.clone(),
                                            _ => b.d = n.clone(),
                                        }
                                        maj = true;
                                    }
                                }
                            });
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(t.couleur);
                    maj |= ui.color_edit_button_srgb(&mut b.couleur).changed();
                    ui.label(t.sch_ep);
                    maj |= ui
                        .add(DragValue::new(&mut b.epaisseur).speed(0.1))
                        .changed();
                });
                if maj {
                    self.dirty = true;
                }
            });
        if !ouverte {
            self.sch_bez_sel = None;
        }
    }

    /// Fenêtre générique d'édition des autres objets du schéma (v1.5) :
    /// noms de points au clavier, valeurs numériques et listes.
    #[allow(clippy::too_many_lines)]
    fn fenetre_schema_objet(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.sch_sel else {
            return;
        };
        if self.schema.get(idx).is_none()
            || matches!(&self.schema[idx], ShObj::Pt(_) | ShObj::Bez(_))
        {
            self.sch_sel = None;
            return;
        }
        // tampon d'édition des sommets nommés (zone, polygone quelconque)
        let kind = sch_objet_kind(&self.schema[idx]);
        if self.sch_ed_obj != Some(idx) || self.sch_ed_kind != kind {
            self.sch_ed_obj = Some(idx);
            self.sch_ed_kind = kind;
            self.sch_ed_txt = sch_noms_source(&self.schema[idx]);
        }
        let mut ouverte = true;
        egui::Window::new(t.sch_editer)
            .open(&mut ouverte)
            .show(ctx, |ui| {
                let Some(o) = self.schema.get_mut(idx) else {
                    return;
                };
                let mut maj = false;
                match o {
                    ShObj::Seg(s) => editeur_segment(ui, s, t, &mut maj),
                    ShObj::Vec(v) => editeur_vecteur(ui, v, t, &mut maj),
                    ShObj::Dro(d) => editeur_droite(ui, d, t, &mut maj),
                    ShObj::Demi(d) => editeur_demi(ui, d, t, &mut maj),
                    ShObj::Cer(c) => editeur_cercle(ui, c, t, &mut maj),
                    ShObj::Ell(e) => editeur_ellipse(ui, e, t, &mut maj),
                    ShObj::Pgn(g) => editeur_polygone(ui, g, t, &mut maj, &mut self.sch_ed_txt),
                    ShObj::Ang(a) => editeur_angle(ui, a, t, &mut maj),
                    ShObj::Zon(z) => editeur_zone(ui, z, t, &mut maj, &mut self.sch_ed_txt),
                    ShObj::Txt(tx) => editeur_texte(ui, tx, t, &mut maj),
                    ShObj::Con(c) => editeur_conique(ui, c, t, &mut maj),
                    ShObj::Tex(x) => editeur_tex(ui, x, t, &mut maj),
                    ShObj::Rap(r) => editeur_rapporteur(ui, r, t, &mut maj),
                    ShObj::Pt(_) | ShObj::Bez(_) => {}
                }
                if maj {
                    self.dirty = true;
                }
            });
        if !ouverte {
            self.sch_sel = None;
        }
    }

    /// Fenêtre Préférences (man. p. 89-90) : sous-ensemble réglages du
    /// repère et de la mise en page, éditables puis enregistrés dans
    /// Preferences_sqn.txt au clic OK (comme l'original).
    fn fenetre_preferences(&mut self, ctx: &egui::Context) {
        if !self.prefs_ouvert {
            return;
        }
        let t = i18n::table(self.lang);
        if self.pref_edit.is_empty() {
            self.pref_edit = self.prefs.reglage_pages();
        }
        let mut ouverte = true;
        egui::Window::new(t.pref_t)
            .open(&mut ouverte)
            .resizable(true)
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(t.pref_texte).weak().small());
                egui::Grid::new("preferences_sqn")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(t.pref_cle).strong().small());
                        ui.label(RichText::new(t.pref_valeur).strong().small());
                        ui.end_row();
                        for (k, v) in self.pref_edit.iter_mut() {
                            ui.label(RichText::new(k.clone()).small());
                            ui.add(TextEdit::singleline(v).desired_width(110.0));
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t.pref_ok).clicked() {
                        for (k, v) in self.pref_edit.clone() {
                            self.prefs.change(&k, &v);
                        }
                        match self.prefs.enregistrer() {
                            Ok(()) => {
                                self.set_status("✔ Preferences_sqn.txt".to_string());
                                self.dirty = true;
                            }
                            Err(e) => self.set_status(format!("✖ {e}")),
                        }
                    }
                    if ui.button(t.pref_std).clicked() {
                        self.prefs = Preferences::standard();
                        self.pref_edit = self.prefs.reglage_pages();
                    }
                });
                ui.add_space(2.0);
                ui.label(RichText::new(t.pref_note).weak().small());
            });
        if !ouverte {
            self.prefs_ouvert = false;
            self.pref_edit.clear();
        }
    }

    /// Fenêtre de la table de valeurs (v1.4, man. p. 96-97) : mode
    /// automatique (première valeur + pas), manuel (expressions
    /// constantes acceptées), défilement d'une ligne, fractions,
    /// copie presse-papier, position sur la feuille.
    fn fenetre_table(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        let Some(idx) = self.table_sel else {
            return;
        };
        if self.tables.get(idx).is_none() {
            self.table_sel = None;
            return;
        }
        // courbes admissibles et aperçu, calculés avant l'édition
        let labels = self.labels_courbes();
        let cands: Vec<(usize, String)> = self
            .curves
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                matches!(
                    c.kind,
                    CurveKind::Fonction { .. } | CurveKind::Parametree { .. }
                )
            })
            .map(|(i, _)| (i, labels[i].clone()))
            .collect();
        let param = self
            .curves
            .get(self.tables[idx].courbe)
            .map(|c| matches!(c.kind, CurveKind::Parametree { .. }))
            .unwrap_or(false);
        let apercu = self.tables[idx].lignes(&self.curves);
        let mut ouverte = true;
        let mut status: Option<String> = None;
        let mut a_ajouter: Option<TableValeurs> = None;
        let mut a_supprimer: Option<usize> = None;
        egui::Window::new(format!("{} — {}", t.tv_titre, idx + 1))
            .open(&mut ouverte)
            .resizable(true)
            .default_width(380.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                let Some(tab) = self.tables.get_mut(idx) else {
                    return;
                };
                ui.horizontal(|ui| {
                    ui.label(t.stat_titre);
                    let re = ui.add(TextEdit::singleline(&mut tab.titre).desired_width(130.0));
                    if re.changed() {
                        *dirty = true;
                    }
                    ui.label(t.tv_courbe);
                    let sel = cands
                        .iter()
                        .find(|(i, _)| *i == tab.courbe)
                        .map(|(_, s)| s.clone())
                        .unwrap_or_else(|| "?".into());
                    ComboBox::from_id_salt(format!("tv-courbe-{idx}"))
                        .selected_text(sel)
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (i, l) in &cands {
                                let s = tab.courbe == *i;
                                if ui.selectable_label(s, l).clicked() {
                                    tab.courbe = *i;
                                    *dirty = true;
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    if ui.radio_value(&mut tab.auto, true, t.tv_auto).clicked() {
                        *dirty = true;
                    }
                    if ui.radio_value(&mut tab.auto, false, t.tv_manuel).clicked() {
                        *dirty = true;
                    }
                });
                if tab.auto {
                    ui.horizontal(|ui| {
                        ui.label(t.tv_x0);
                        let re = ui.add(DragValue::new(&mut tab.x0).speed(0.05));
                        ui.label(t.tv_pas);
                        let re2 = ui.add(DragValue::new(&mut tab.pas).speed(0.005));
                        if re.changed() || re2.changed() {
                            *dirty = true;
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.label(t.tv_valeurs);
                        let re = ui.add(TextEdit::singleline(&mut tab.xs_txt).desired_width(180.0));
                        if re.changed() {
                            *dirty = true;
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(t.tv_depart);
                    if ui.button("◀").clicked() {
                        tab.depart -= 1;
                        *dirty = true;
                    }
                    // valeur de la prochaine ligne affichée
                    ui.label(if tab.auto {
                        tabval::nombre(tab.x0 + tab.depart as f64 * tab.pas)
                    } else {
                        format!("{}", tab.depart + 1)
                    });
                    if ui.button("▶").clicked() {
                        tab.depart += 1;
                        *dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut tab.fractions, t.tv_fractions).changed() {
                        *dirty = true;
                    }
                    if ui.checkbox(&mut tab.dessiner, t.tv_dessiner).changed() {
                        *dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.tv_placer);
                    let x = ui.add(DragValue::new(&mut tab.x_mm).speed(0.5));
                    let y = ui.add(DragValue::new(&mut tab.y_mm).speed(0.5));
                    if x.changed() || y.changed() {
                        *dirty = true;
                    }
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button(t.tv_copier).clicked() {
                        if let Ok(lgs) = &apercu {
                            let mut txt = String::new();
                            if param {
                                txt.push_str("t\tx\ty\n");
                            } else {
                                txt.push_str("x\ty\n");
                            }
                            for lg in lgs {
                                if param {
                                    txt.push_str(&format!("{}\t{}\t{}\n", lg.u, lg.v, lg.w));
                                } else {
                                    txt.push_str(&format!("{}\t{}\n", lg.u, lg.w));
                                }
                            }
                            ctx.output_mut(|o| o.copied_text = txt);
                            status = Some("✔ presse-papier".into());
                        } else {
                            status = Some("✖ table vide".into());
                        }
                    }
                    if ui.button(t.tv_nouvelle).clicked() {
                        a_ajouter = Some(tab.clone());
                    }
                    if ui.button(t.tv_suppr).clicked() {
                        a_supprimer = Some(idx);
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                // aperçu de la table, calculé à chaque frame
                match &apercu {
                    Ok(lgs) => {
                        egui::Grid::new(format!("tv-apercu-{idx}"))
                            .striped(true)
                            .show(ui, |ui| {
                                if param {
                                    ui.label(RichText::new("t").monospace().strong());
                                    ui.label(RichText::new("x").monospace().strong());
                                } else {
                                    ui.label(RichText::new("x").monospace().strong());
                                }
                                ui.label(RichText::new("y").monospace().strong());
                                ui.end_row();
                                for lg in lgs {
                                    ui.label(RichText::new(&lg.u).monospace());
                                    if param {
                                        ui.label(RichText::new(&lg.v).monospace());
                                    }
                                    ui.label(RichText::new(&lg.w).monospace());
                                    ui.end_row();
                                }
                            });
                    }
                    Err(e) => {
                        ui.add_space(2.0);
                        ui.label(RichText::new(e).weak().small());
                    }
                }
            });
        if let Some(nv) = a_ajouter {
            self.tables.push(nv);
            self.table_sel = Some(self.tables.len() - 1);
            self.dirty = true;
        }
        if let Some(i) = a_supprimer {
            self.tables.remove(i);
            self.table_sel = None;
            self.dirty = true;
        }
        if let Some(m) = status {
            self.set_status(m);
        }
        if !ouverte {
            self.table_sel = None;
        }
    }

    /// Fenêtre d'intégration numérique (v1.4, man. p. 97-99) :
    /// rectangles (gauche, droite, points-milieux) ou trapèzes, avec
    /// encadrement inscrit/exinscrit.
    fn fenetre_integration(&mut self, ctx: &egui::Context) {
        if !self.integ_ouvert {
            return;
        }
        let t = i18n::table(self.lang);
        // la courbe visée doit exister et être une fonction
        let valide = self
            .integ_curve
            .and_then(|i| self.curves.get(i))
            .map(|c| matches!(c.kind, CurveKind::Fonction { .. }))
            .unwrap_or(false);
        if !valide {
            self.integ_curve = self
                .curves
                .iter()
                .position(|c| matches!(c.kind, CurveKind::Fonction { .. }));
            self.integ_res = None;
            if self.integ_curve.is_none() {
                let mut ouverte = true;
                egui::Window::new(t.integ_t)
                    .open(&mut ouverte)
                    .show(ctx, |ui| {
                        ui.label(RichText::new(t.calc_aucune_fonction).weak().small());
                    });
                if !ouverte {
                    self.integ_ouvert = false;
                }
                return;
            }
        }
        let labels = self.labels_courbes();
        let cands: Vec<(usize, String)> = self
            .curves
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.kind, CurveKind::Fonction { .. }))
            .map(|(i, _)| (i, labels[i].clone()))
            .collect();
        let mut ouverte = true;
        egui::Window::new(t.integ_t)
            .open(&mut ouverte)
            .resizable(true)
            .default_width(390.0)
            .show(ctx, |ui| {
                let dirty = &mut self.dirty;
                ui.horizontal(|ui| {
                    ui.label(t.calc_f);
                    if let Some(ic) = self.integ_curve {
                        let sel = cands
                            .iter()
                            .find(|(i, _)| *i == ic)
                            .map(|(_, s)| s.clone())
                            .unwrap_or_default();
                        ComboBox::from_id_salt("integ-courbe")
                            .selected_text(sel)
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (i, l) in &cands {
                                    if ui.selectable_label(*i == ic, l).clicked() {
                                        self.integ_curve = Some(*i);
                                        self.integ_res = None;
                                        *dirty = true;
                                    }
                                }
                            });
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.calc_intervalle);
                    let a = ui.add(DragValue::new(&mut self.integ_a).speed(0.05));
                    ui.label(t.calc_to);
                    let b = ui.add(DragValue::new(&mut self.integ_b).speed(0.05));
                    if a.changed() || b.changed() {
                        self.integ_res = None;
                        *dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(t.integ_subdiv);
                    if ui
                        .add(DragValue::new(&mut self.integ_n).range(1..=500))
                        .changed()
                    {
                        self.integ_res = None;
                        *dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    for (m, lbl) in [
                        (Methode::Gauche, t.meth_gauche),
                        (Methode::Droite, t.meth_droite),
                        (Methode::Milieu, t.meth_milieu),
                        (Methode::Trapezes, t.meth_trapezes),
                    ] {
                        if ui.radio_value(&mut self.integ_methode, m, lbl).clicked() {
                            self.integ_res = None;
                            *dirty = true;
                        }
                    }
                });
                if ui.button(t.integ_calc).clicked() {
                    let ic = self.integ_curve.unwrap_or(0);
                    let expr = match self.curves.get(ic).map(|c| &c.kind) {
                        Some(CurveKind::Fonction { expr, .. }) => expr.clone(),
                        _ => String::new(),
                    };
                    let n = self.integ_n.max(1);
                    let m = self.integ_methode;
                    let (a, b) = (self.integ_a, self.integ_b);
                    // la fermeture capture l'expression par référence :
                    // elle est copiable et sert aux deux calculs
                    let env = env_curve(&self.curves, ic);
                    let f = |x: f64| eval_fonction_env(&expr, x, &env).unwrap_or(f64::NAN);
                    let v = somme(f, a, b, n, m);
                    let (inf, sup) = encadrement(f, a, b, n);
                    self.integ_res = Some((v, inf, sup));
                }
                if let Some((v, inf, sup)) = self.integ_res {
                    ui.add_space(3.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(t.integ_valeur);
                        ui.strong(tabval::nombre(v));
                    });
                    ui.label(format!(
                        "{} : {} ≤ ∫ ≤ {}",
                        t.integ_encadre,
                        tabval::nombre(inf),
                        tabval::nombre(sup)
                    ));
                }
            });
        if !ouverte {
            self.integ_ouvert = false;
        }
    }

    fn section_repere(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.repere);
        ui.horizontal(|ui| {
            ui.label(t.origine);
            if ui
                .add(DragValue::new(&mut self.page.cx).speed(0.1))
                .changed()
            {
                self.dirty = true;
            }
            ui.label(";");
            if ui
                .add(DragValue::new(&mut self.page.cy).speed(0.1))
                .changed()
            {
                self.dirty = true;
            }
            ui.label(")");
        });
        ui.horizontal(|ui| {
            ui.label(t.largeur);
            if ui
                .add(
                    DragValue::new(&mut self.page.width_mm)
                        .speed(1.0)
                        .suffix(" mm")
                        .range(20.0..=1189.0),
                )
                .changed()
            {
                self.dirty = true;
            }
            ui.label(t.hauteur);
            if ui
                .add(
                    DragValue::new(&mut self.page.height_mm)
                        .speed(1.0)
                        .suffix(" mm")
                        .range(20.0..=1189.0),
                )
                .changed()
            {
                self.dirty = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(t.unite);
            if ui
                .add(
                    DragValue::new(&mut self.page.unit_mm)
                        .speed(0.5)
                        .suffix(" mm")
                        .range(1.0..=100.0),
                )
                .changed()
            {
                self.dirty = true;
            }
            ui.small(t.grille);
        });
        // unité propre à l'axe des ordonnées (v0.4+, unités séparées de
        // l'original) ; bouton Ajouter si l'unité de X est partagée
        ui.horizontal(|ui| match self.page.unit_y_mm {
            None => {
                ui.label(t.unite_oy_vierge);
                if ui.small_button("➕").clicked() {
                    self.page.unit_y_mm = Some(self.page.unit_mm);
                    self.dirty = true;
                }
            }
            Some(ref mut uy) => {
                ui.label(t.unite_oy);
                if ui
                    .add(
                        DragValue::new(uy)
                            .speed(0.5)
                            .suffix(" mm")
                            .range(1.0..=100.0),
                    )
                    .changed()
                {
                    self.dirty = true;
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.checkbox(&mut self.page.log_x, "log X").changed() {
                self.dirty = true;
            }
            if ui.checkbox(&mut self.page.log_y, "log Y").changed() {
                self.dirty = true;
            }
            if ui.button(t.recentrer).clicked() {
                self.page.cx = 0.0;
                self.page.cy = 0.0;
                self.zoom = 1.0;
                self.view_offset = Vec2::ZERO;
                self.dirty = true;
            }
        });
    }

    fn section_export(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.strong(t.export);
        ui.horizontal(|ui| {
            if ui.button("SVG (sinequanon.svg)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.svg");
                match render::write_svg_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    &path,
                ) {
                    Ok(n) => self.set_status(format!("✔ {} écrit ({} octets)", path.display(), n)),
                    Err(e) => self.set_status(format!("✖ Échec SVG : {e}")),
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button("PNG (sinequanon.png)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.png");
                match render::write_png_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    self.px_per_mm as f64,
                    &path,
                ) {
                    Ok(()) => self.set_status(format!("✔ {} écrit", path.display())),
                    Err(e) => self.set_status(format!("✖ Échec PNG : {e}")),
                }
            }
            if ui.button("BMP (sinequanon.bmp)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.bmp");
                match render::write_bmp_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    self.px_per_mm as f64,
                    &path,
                ) {
                    Ok(()) => self.set_status(format!("✔ {} écrit", path.display())),
                    Err(e) => self.set_status(format!("✖ Échec BMP : {e}")),
                }
            }
            if ui.button("GIF (sinequanon.gif)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.gif");
                match render::write_gif_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    self.px_per_mm as f64,
                    &path,
                ) {
                    Ok(()) => self.set_status(format!("✔ {} écrit", path.display())),
                    Err(e) => self.set_status(format!("✖ Échec GIF : {e}")),
                }
            }
            if ui.button("EPS (sinequanon.eps)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.eps");
                match render::write_eps_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    self.px_per_mm as f64,
                    &path,
                ) {
                    Ok(()) => self.set_status(format!("✔ {} écrit", path.display())),
                    Err(e) => self.set_status(format!("✖ Échec EPS : {e}")),
                }
            }
            if ui.button("PDF (sinequanon.pdf)").clicked() {
                let data = self.export_data();
                let path = PathBuf::from("sinequanon.pdf");
                let (mg, mh) = self.prefs.marges();
                match pdf::write_pdf_file(
                    &self.page,
                    &data,
                    &self.droites,
                    &self.ineqs,
                    &self.annots,
                    &self.tableaux,
                    &self.stats,
                    &self.boites,
                    &self.suites,
                    &self.serie2,
                    &self.arbres,
                    &self.simus,
                    &self.curves,
                    &self.tables,
                    &self.schema,
                    self.px_per_mm as f64,
                    mg,
                    mh,
                    self.prefs.portrait(),
                    &path,
                ) {
                    Ok(()) => self.set_status(format!("✔ {} écrit", path.display())),
                    Err(e) => self.set_status(format!("✖ Échec PDF : {e}")),
                }
            }
            ui.label(t.resolution);
            ui.add(
                DragValue::new(&mut self.px_per_mm)
                    .suffix(" px/mm")
                    .range(1.0..=12.0),
            );
        });
        if let Some((msg, t)) = &self.status {
            if t.elapsed().as_secs() < 10 {
                ui.add_space(4.0);
                ui.label(RichText::new(msg).small());
            }
        }
    }

    fn zone_dessin(&mut self, ui: &mut Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let fit = (rect.width() / self.page.width_mm as f32)
            .min(rect.height() / self.page.height_mm as f32)
            .max(0.5);
        let ppm = (fit * self.zoom).max(0.2);

        // --- interactions (extraites avant le dessin) ---
        let drag = if response.dragged() {
            response.drag_delta()
        } else {
            Vec2::ZERO
        };
        let wheel = ui.input(|i| i.raw_scroll_delta.y);
        let hover = response.hover_pos();
        if drag != Vec2::ZERO {
            self.view_offset += drag;
        }
        if wheel != 0.0 {
            if let Some(pos) = hover {
                let factor = (-wheel * 0.0015).exp();
                let ppm2 = (ppm * factor).clamp(fit * 0.25, fit * 8.0);
                if (ppm2 - ppm).abs() > f32::EPSILON {
                    let page_w = self.page.width_mm as f32 * ppm;
                    let page_h = self.page.height_mm as f32 * ppm;
                    let page_min =
                        rect.center() - Vec2::new(page_w, page_h) / 2.0 + self.view_offset;
                    let mm = ((pos.x - page_min.x) / ppm, (pos.y - page_min.y) / ppm);
                    let page_w2 = self.page.width_mm as f32 * ppm2;
                    let page_h2 = self.page.height_mm as f32 * ppm2;
                    let want_min = Pos2::new(pos.x - mm.0 * ppm2, pos.y - mm.1 * ppm2);
                    let centered_min = rect.center() - Vec2::new(page_w2, page_h2) / 2.0;
                    self.view_offset = want_min - centered_min;
                    self.zoom = ppm2 / fit;
                }
            }
        }
        // limitation du décalage pour garder la page à portée
        let page_w = self.page.width_mm as f32 * ppm;
        let page_h = self.page.height_mm as f32 * ppm;
        let max_off = Vec2::new(page_w.max(rect.width()), page_h.max(rect.height()));
        self.view_offset = self.view_offset.clamp(-max_off, max_off);

        // --- dessin ---
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, Color32::from_rgb(226, 228, 232));
        let page_rect = Rect::from_min_size(
            rect.center() - Vec2::new(page_w, page_h) / 2.0 + self.view_offset,
            Vec2::new(page_w, page_h),
        );
        painter.rect_filled(page_rect, 0.0, Color32::WHITE);
        painter.rect_stroke(
            page_rect,
            0.0,
            Stroke::new(1.0_f32, Color32::from_rgb(150, 150, 155)),
        );

        self.dessine_grille(&painter, page_rect, ppm);
        self.dessine_axes(&painter, page_rect, ppm);
        self.dessine_ineqs(&painter, page_rect, ppm);
        self.dessine_courbes(&painter, page_rect, ppm);
        self.dessine_droites(&painter, page_rect, ppm);
        self.dessine_annots(&painter, page_rect, ppm);
        self.dessine_schema(&painter, page_rect, ppm);
        self.dessine_tableaux(&painter, page_rect, ppm);
        self.dessine_stats(&painter, page_rect, ppm);

        // lecture des coordonnées sous le curseur
        if let Some(pos) = hover {
            let mm = (
                (pos.x - page_rect.min.x) / ppm,
                (pos.y - page_rect.min.y) / ppm,
            );
            let ux = self.page.x_at_mm(mm.0 as f64);
            let uy = self.page.y_at_mm(mm.1 as f64);
            if ux.is_finite() && uy.is_finite() {
                painter.text(
                    Pos2::new(rect.left() + 8.0, rect.bottom() - 10.0),
                    Align2::LEFT_BOTTOM,
                    format!("x = {ux:.4}    y = {uy:.4}"),
                    FontId::monospace(12.0),
                    Color32::from_rgb(40, 40, 60),
                );
            }
        }
    }

    /// Section « Statistiques à une variable » du panneau latéral (v0.4).
    fn section_statistiques(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        ui.horizontal(|ui| {
            ui.strong(t.stats);
            if ui.button(t.m_stat).clicked() {
                if self.stats.is_empty() {
                    // exemple du manuel (p.45) comme contenu par défaut
                    self.stats.push(stats::exemple_enfants());
                }
                self.stat_sel = Some(0);
                // le volet suit les données
                self.stat_volet = match &self.stats[0].donnees {
                    Donnees::Quali(_) => 0,
                    Donnees::Isolees(_) => 1,
                    Donnees::Classes(_) => 2,
                };
                self.dirty = true;
            }
        });
        let mut to_delete: Option<usize> = None;
        let mut to_toggle: Option<usize> = None;
        for (i, s) in self.stats.iter().enumerate() {
            let label = if s.titre.is_empty() {
                format!("{} {}", t.stats, i + 1)
            } else {
                s.titre.lines().next().unwrap_or("").to_string()
            };
            ui.horizontal(|ui| {
                let vis = if s.dessiner { "◉" } else { "○" };
                if ui
                    .add(egui::Label::new(RichText::new(vis).size(16.0)).sense(Sense::click()))
                    .clicked()
                {
                    to_toggle = Some(i);
                }
                if ui
                    .add(egui::Label::new(RichText::new(label).small()).sense(Sense::click()))
                    .clicked()
                {
                    self.stat_sel = Some(i);
                    // le volet suit les données de la série cliquée
                    self.stat_volet = match &self.stats[i].donnees {
                        Donnees::Quali(_) => 0,
                        Donnees::Isolees(_) => 1,
                        Donnees::Classes(_) => 2,
                    };
                }
                if ui.small_button("✕").clicked() {
                    to_delete = Some(i);
                }
            });
        }
        if let Some(i) = to_toggle {
            if let Some(s) = self.stats.get_mut(i) {
                s.dessiner = !s.dessiner;
                self.dirty = true;
            }
        }
        if let Some(i) = to_delete {
            self.stats.remove(i);
            self.stat_sel = None;
            self.dirty = true;
        }
    }

    /// Fenêtre « Statistiques à une variable » : 4 volets, saisie des
    /// données et panneau Calculs comme dans l'original.
    fn fenetre_stat(&mut self, ctx: &egui::Context) {
        let t = i18n::table(self.lang);
        if self.stat_sel.is_none() {
            return;
        }
        if self.stats.is_empty() {
            self.stat_sel = None;
            return;
        }
        let mut ouverte = true;
        egui::Window::new(t.stats)
            .open(&mut ouverte)
            .resizable(true)
            .default_width(560.0)
            .show(ctx, |ui| {
                self.vois_stat(ui);
            });
        if !ouverte {
            self.stat_sel = None;
        }
    }

    /// Volets de la fenêtre statistique (0 quali, 1 isolées, 2 classes,
    /// 3 boîtes multiples) ; le volet actif est `self.stat_volet`.
    fn vois_stat(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        // démontrer le volet dans le combo (4 volets comme l'original)
        let volet = self.stat_volet;
        let labels = [t.v_quali, t.v_isolees, t.v_classes, t.v_boites];
        ui.horizontal(|ui| {
            ui.label(t.volet);
            ComboBox::from_id_salt("volet-stat")
                .selected_text(labels[volet.min(labels.len() - 1)])
                .show_ui(ui, |ui| {
                    for (i, l) in labels.iter().enumerate() {
                        if ui.selectable_label(volet == i, *l).clicked() && volet != i {
                            self.stat_volet = i;
                            if i < 3 {
                                // adapter données et style au volet choisi,
                                // comme une boîte de saisie vierge
                                self.reinit_volet(i);
                            }
                            self.dirty = true;
                        }
                    }
                });
        });
        ui.separator();
        // 4e volet : boîtes à moustaches multiples (objet séparé)
        if self.stat_volet == 3 {
            self.vois_boites(ui);
            return;
        }
        let idx = self.stat_sel.unwrap_or(0);
        if self.stats.get(idx).is_none() {
            return;
        }
        let s = &mut self.stats[idx];
        // emprunt disjoint : les closures écrivent ce compteur
        let dirty = &mut self.dirty;
        ui.horizontal(|ui| {
            ui.label(t.stat_titre);
            if ui
                .add(TextEdit::singleline(&mut s.titre).desired_width(240.0))
                .changed()
            {
                *dirty = true;
            }
        });
        ui.checkbox(&mut s.dessiner, t.stat_dessiner);
        // exemples du manuel (p. 43-45), comme les Var1..Var8 des tableaux
        let mut to_load: Option<usize> = None;
        ui.horizontal(|ui| {
            ui.label(t.exemples);
            if ui.small_button("Enfants").clicked() {
                to_load = Some(0);
            }
            if ui.small_button("Salaires").clicked() {
                to_load = Some(1);
            }
            if ui.small_button("Diplômes").clicked() {
                to_load = Some(2);
            }
        });
        if let Some(k) = to_load {
            // le volet suit les données de l'exemple ; le style vient avec
            self.stat_volet = [1, 2, 0][k];
            *s = match k {
                0 => stats::exemple_enfants(),
                1 => stats::exemple_salaires(),
                _ => stats::exemple_quali(),
            };
            *dirty = true;
        }
        // style du graphique, selon le volet
        let styles: &[(Style, &str)] = match self.stat_volet {
            0 => &[
                (Style::Camembert, t.st_camembert),
                (Style::Histogramme, t.st_histogramme),
            ],
            1 => &[
                (Style::Batons, t.st_batons),
                (Style::Boite, t.st_boite),
                (Style::BoiteAvecDeciles, t.st_boite_deciles),
                (Style::LoiProba, t.st_loi),
            ],
            _ => &[
                (Style::Histogramme, t.st_histogramme),
                (Style::Batons, t.st_batons),
                (Style::Boite, t.st_boite),
                (Style::BoiteAvecDeciles, t.st_boite_deciles),
                (Style::FreqCumul, t.st_cumul),
                (Style::DroiteHenry, t.st_henry),
                (Style::LoiProba, t.st_loi),
            ],
        };
        ui.horizontal(|ui| {
            ui.label(t.style);
            let courant = styles
                .iter()
                .find(|(st, _)| *st == s.style)
                .map(|(_, l)| *l)
                .unwrap_or("");
            ComboBox::from_id_salt("style-stat")
                .selected_text(courant)
                .show_ui(ui, |ui| {
                    for (st, l) in styles {
                        let sel = s.style == *st;
                        if ui.selectable_label(sel, *l).clicked() && !sel {
                            s.style = *st;
                            *dirty = true;
                        }
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(t.stat_visualiser);
            let courant = match s.visualiser {
                Visualiser::MedianeSeulement => t.vis_mediane,
                Visualiser::MedianeEtQuartiles => t.vis_q,
                Visualiser::Tous => t.vis_tous,
            };
            ComboBox::from_id_salt("visualiser")
                .selected_text(courant)
                .show_ui(ui, |ui| {
                    let vals = [
                        (Visualiser::MedianeSeulement, t.vis_mediane),
                        (Visualiser::MedianeEtQuartiles, t.vis_q),
                        (Visualiser::Tous, t.vis_tous),
                    ];
                    for (v, l) in vals {
                        let sel = s.visualiser == v;
                        if ui.selectable_label(sel, l).clicked() && !sel {
                            s.visualiser = v;
                            *dirty = true;
                        }
                    }
                });
        });
        // options propres aux styles « classes »
        if matches!(s.donnees, Donnees::Classes(_)) {
            ui.horizontal(|ui| {
                if ui.checkbox(&mut s.avec_pct, t.st_avec_pct).changed() {
                    *dirty = true;
                }
                ui.label(t.st_canaux);
                if ui
                    .add(DragValue::new(&mut s.canaux).speed(0.1).range(0.01..=1e9))
                    .changed()
                {
                    *dirty = true;
                }
                if ui.checkbox(&mut s.aff_effectifs, t.st_effectifs).changed() {
                    *dirty = true;
                }
            });
            if s.style == Style::FreqCumul {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut s.croissantes, t.st_croiss).changed() {
                        *dirty = true;
                    }
                    if ui.checkbox(&mut s.decroissantes, t.st_decroiss).changed() {
                        *dirty = true;
                    }
                });
            }
        }
        ui.separator();
        // saisie : grille éditable selon le volet
        match &mut s.donnees {
            Donnees::Quali(mods) => {
                egui::Grid::new("quali").striped(true).show(ui, |ui| {
                    ui.strong(t.stat_nom);
                    ui.strong(t.stat_effectif);
                    ui.end_row();
                    for m in mods.iter_mut() {
                        if ui
                            .add(TextEdit::singleline(&mut m.nom).desired_width(200.0))
                            .changed()
                        {
                            *dirty = true;
                        }
                        if ui.add(DragValue::new(&mut m.n).range(0.0..=1e12)).changed() {
                            *dirty = true;
                        }
                        ui.end_row();
                    }
                });
                if ui.button(t.st_aj_ligne).clicked() {
                    let n = mods.len();
                    mods.push(stats::Modalite {
                        nom: format!("modalité {n}"),
                        n: 1.0,
                        couleur: stats::COULEURS_MODALITES[n % 7],
                    });
                    *dirty = true;
                }
            }
            Donnees::Isolees(vals) => {
                egui::Grid::new("isolees").striped(true).show(ui, |ui| {
                    ui.strong(t.stat_valeur);
                    ui.strong(t.stat_effectif);
                    ui.end_row();
                    for r in vals.iter_mut() {
                        if ui
                            .add(DragValue::new(&mut r.v).speed(0.1).range(-1e12..=1e12))
                            .changed()
                        {
                            *dirty = true;
                        }
                        if ui.add(DragValue::new(&mut r.n).range(0.0..=1e12)).changed() {
                            *dirty = true;
                        }
                        ui.end_row();
                    }
                });
                if ui.button(t.st_aj_ligne).clicked() {
                    vals.push(stats::ValEff { v: 0.0, n: 1.0 });
                    *dirty = true;
                }
            }
            Donnees::Classes(c) => {
                egui::Grid::new("classes").striped(true).show(ui, |ui| {
                    ui.strong(t.stat_borne_inf);
                    ui.strong(t.stat_borne_sup);
                    ui.strong(t.stat_effectif);
                    ui.end_row();
                    for r in c.iter_mut() {
                        for x in [&mut r.a, &mut r.b, &mut r.n] {
                            if ui
                                .add(DragValue::new(x).speed(1.0).range(0.0..=1e12))
                                .changed()
                            {
                                *dirty = true;
                            }
                        }
                        ui.end_row();
                    }
                });
                if ui.button(t.st_aj_ligne).clicked() {
                    let b = c.last().map(|x| x.b).unwrap_or(0.0);
                    c.push(stats::Classe {
                        a: b,
                        b: b + 100.0,
                        n: 1.0,
                    });
                    *dirty = true;
                }
            }
        }
        // module probabilités (v0.5) : loi de probabilité affichée
        if s.style == Style::LoiProba {
            let loi = s.loi.or_else(|| {
                s.parametres().map(|pr| Loi::Normal {
                    mu: pr.moyenne,
                    sigma: pr.sigma.max(0.5),
                })
            });
            if let Some(loi) = loi {
                ui.strong(t.st_loi);
                ui.label(loi.nom());
                ui.label(RichText::new(loi.description()).strong());
                if let Some(pr) = s.parametres() {
                    ui.label(format!(
                        "{} : {}",
                        t.st_proba,
                        stats::num(loi.probabilite(pr.moyenne))
                    ));
                }
            }
        }
        // panneau Calculs, valeurs à la française comme l'original
        if let Some(pr) = s.parametres() {
            ui.strong(t.stat_calculs);
            egui::Grid::new("calculs").num_columns(2).show(ui, |ui| {
                for (lbl, val) in [
                    (t.st_n, pr.n),
                    (t.st_somme, pr.somme),
                    (t.st_moyenne, pr.moyenne),
                    (t.st_sigma, pr.sigma),
                    (t.st_min, pr.minimum),
                    (t.st_max, pr.maximum),
                    (t.st_d1, pr.d1),
                    (t.st_q1, pr.q1),
                    (t.st_med, pr.mediane),
                    (t.st_q3, pr.q3),
                    (t.st_d9, pr.d9),
                ] {
                    ui.label(lbl);
                    ui.label(RichText::new(stats::num(val)).strong());
                    ui.end_row();
                }
            });
        } else {
            // volet qualitatif : l'original n'y autorise aucun calcul
            ui.weak(t.st_aucun_calcul);
        }
    }

    /// Réinitialise les données au volet i (contenu « vierge »), en
    /// conservant titre et couleur ; style compatible avec le volet.
    fn reinit_volet(&mut self, i: usize) {
        let Some(idx) = self.stat_sel else {
            return;
        };
        let Some(s) = self.stats.get_mut(idx) else {
            return;
        };
        if !s.donnees.est_volet(i) {
            s.donnees = match i {
                0 => Donnees::Quali(vec![stats::Modalite {
                    nom: "modalité 1".into(),
                    n: 1.0,
                    couleur: stats::COULEURS_MODALITES[0],
                }]),
                1 => Donnees::Isolees(vec![stats::ValEff { v: 1.0, n: 1.0 }]),
                _ => Donnees::Classes(vec![stats::Classe {
                    a: 0.0,
                    b: 100.0,
                    n: 1.0,
                }]),
            };
        }
        // style compatible avec les données du volet
        match s.donnees {
            Donnees::Quali(_) => {
                if s.style != Style::Camembert && s.style != Style::Histogramme {
                    s.style = Style::Camembert;
                }
            }
            Donnees::Isolees(_) => {
                if matches!(
                    s.style,
                    Style::Histogramme | Style::FreqCumul | Style::DroiteHenry | Style::LoiProba
                ) {
                    s.style = Style::Batons;
                }
            }
            Donnees::Classes(_) => {
                if s.style == Style::Batons {
                    s.style = Style::Histogramme;
                }
            }
        }
    }

    /// Éditeur du 4e volet : boîtes à moustaches multiples.
    fn vois_boites(&mut self, ui: &mut Ui) {
        let t = i18n::table(self.lang);
        if self.boites.is_empty() {
            self.boites.push(BoitesMultiples::default());
            self.dirty = true;
        }
        ui.horizontal(|ui| {
            ui.label(t.stat_titre);
            if ui
                .add(TextEdit::singleline(&mut self.boites[0].titre).desired_width(240.0))
                .changed()
            {
                self.dirty = true;
            }
        });
        ui.checkbox(&mut self.boites[0].dessiner, t.stat_dessiner);
        egui::Grid::new("boites").striped(true).show(ui, |ui| {
            ui.strong(t.st_legende);
            ui.strong(t.st_min);
            ui.strong("D1");
            ui.strong(t.st_q1);
            ui.strong(t.st_med);
            ui.strong(t.st_q3);
            ui.strong("D9");
            ui.strong(t.st_max);
            ui.end_row();
            for b in self.boites[0].boites.iter_mut() {
                if ui
                    .add(TextEdit::singleline(&mut b.legende).desired_width(110.0))
                    .changed()
                {
                    self.dirty = true;
                }
                for x in [
                    &mut b.min,
                    &mut b.d1.get_or_insert(0.0),
                    &mut b.q1,
                    &mut b.med.get_or_insert(0.0),
                    &mut b.q3,
                    &mut b.d9.get_or_insert(0.0),
                    &mut b.max,
                ] {
                    if ui
                        .add(DragValue::new(x).speed(1.0).range(-1e12..=1e12))
                        .changed()
                    {
                        self.dirty = true;
                    }
                }
                ui.end_row();
            }
        });
        if ui.button(t.st_aj_ligne).clicked() {
            let n = self.boites[0].boites.len();
            self.boites[0].boites.push(stats::BoiteMultiple {
                legende: format!("série {}", n + 1),
                min: 0.0,
                q1: 1.0,
                med: Some(2.0),
                q3: 3.0,
                max: 4.0,
                d1: None,
                d9: None,
                couleur: stats::LIME,
            });
            self.dirty = true;
        }
    }

    /// Rendu des pièces de dessin (mm page, Y vers le bas) partagé
    /// par les séries statistiques, les arbres, les simulations… et
    /// le schéma géométrique (v1.3-1.6) dans l'aperçu.
    fn dessine_pieces(
        &self,
        painter: &egui::Painter,
        page_rect: Rect,
        ppm: f32,
        pieces: &[PieceStats],
    ) {
        let px = |x: f64, y: f64| {
            Pos2::new(
                page_rect.left() + x as f32 * ppm,
                page_rect.top() + y as f32 * ppm,
            )
        };
        for piece in pieces {
            match piece {
                PieceStats::Fond { mm, w, h } => {
                    painter.rect_filled(
                        Rect::from_min_size(
                            px(mm.0, mm.1),
                            Vec2::new(*w as f32 * ppm, *h as f32 * ppm),
                        ),
                        0.0,
                        Color32::WHITE,
                    );
                }
                PieceStats::Rect {
                    mm,
                    w,
                    h,
                    fill,
                    stroke,
                } => {
                    let r_ = Rect::from_min_size(
                        px(mm.0, mm.1),
                        Vec2::new(*w as f32 * ppm, *h as f32 * ppm),
                    );
                    if let Some(c) = fill {
                        painter.rect_filled(r_, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
                    }
                    let (stc, stw) = stroke;
                    painter.rect_stroke(
                        r_,
                        0.0,
                        Stroke::new(
                            (*stw as f32 * ppm).clamp(0.7, 4.0),
                            Color32::from_rgb(stc[0], stc[1], stc[2]),
                        ),
                    );
                }
                PieceStats::Poly { pts, fill, stroke } => {
                    let pl: Vec<Pos2> = pts.iter().map(|(x, y)| px(*x, *y)).collect();
                    if let Some(c) = fill {
                        painter.add(egui::Shape::convex_polygon(
                            pl.clone(),
                            Color32::from_rgb(c[0], c[1], c[2]),
                            Stroke::NONE,
                        ));
                    }
                    if let Some((c, w)) = stroke {
                        let mut pl2 = pl;
                        if let Some(first) = pl2.first().copied() {
                            pl2.push(first);
                        }
                        painter.add(egui::Shape::line(
                            pl2,
                            Stroke::new(
                                (*w as f32 * ppm).clamp(0.7, 4.0),
                                Color32::from_rgb(c[0], c[1], c[2]),
                            ),
                        ));
                    }
                }
                PieceStats::Ligne {
                    x0,
                    y0,
                    x1,
                    y1,
                    c,
                    w,
                } => {
                    painter.line_segment(
                        [px(*x0, *y0), px(*x1, *y1)],
                        Stroke::new(
                            (*w as f32 * ppm).clamp(0.7, 8.0),
                            Color32::from_rgb(c[0], c[1], c[2]),
                        ),
                    );
                }
                PieceStats::Pointille {
                    x0,
                    y0,
                    x1,
                    y1,
                    c,
                    w,
                } => {
                    for sh in egui::Shape::dashed_line(
                        &[px(*x0, *y0), px(*x1, *y1)],
                        Stroke::new(
                            (*w as f32 * ppm).clamp(0.7, 4.0),
                            Color32::from_rgb(c[0], c[1], c[2]),
                        ),
                        4.0,
                        3.0,
                    ) {
                        painter.add(sh);
                    }
                }
                PieceStats::Disque {
                    c: centre,
                    r: ray,
                    fill,
                    stroke,
                } => {
                    painter.circle_filled(
                        px(centre.0, centre.1),
                        (*ray as f32 * ppm).max(1.5),
                        Color32::from_rgb(fill[0], fill[1], fill[2]),
                    );
                    if let Some((c, w)) = stroke {
                        painter.circle_stroke(
                            px(centre.0, centre.1),
                            (*ray as f32 * ppm).max(1.5),
                            Stroke::new(
                                (*w as f32 * ppm).clamp(0.7, 3.0),
                                Color32::from_rgb(c[0], c[1], c[2]),
                            ),
                        );
                    }
                }
                PieceStats::Texte {
                    mm,
                    txt,
                    c,
                    taille,
                    ancre,
                    vertical,
                    gras,
                    ..
                } => {
                    let colour = Color32::from_rgb(c[0], c[1], c[2]);
                    let font = FontId::proportional((*taille as f32 * ppm).max(3.0));
                    let align = match (*ancre, *vertical) {
                        ("start", false) => Align2::LEFT_CENTER,
                        ("end", false) => Align2::RIGHT_CENTER,
                        (_, false) => Align2::CENTER_CENTER,
                        // vertical : chars empilés du bas vers le haut
                        (_, true) => Align2::CENTER_CENTER,
                    };
                    if *vertical {
                        let u = (*taille as f32 * ppm).max(3.0) * 1.15;
                        let total = txt.chars().count() as f32 * u;
                        let (ax, ay) = match *ancre {
                            "end" => (mm.0, mm.1),
                            "middle" => (mm.0, mm.1 + total as f64 / (2.0 * ppm as f64)),
                            _ => (mm.0, mm.1 + total as f64 / ppm as f64),
                        };
                        let mut ycur = ay + (total / 2.0) as f64 / ppm as f64;
                        for ch in txt.chars() {
                            painter.text(
                                px(ax, ycur),
                                Align2::CENTER_CENTER,
                                ch.to_string(),
                                font.clone(),
                                colour,
                            );
                            if *gras {
                                painter.text(
                                    px(ax + 0.35, ycur),
                                    Align2::CENTER_CENTER,
                                    ch.to_string(),
                                    font.clone(),
                                    colour,
                                );
                            }
                            ycur -= (u / ppm) as f64;
                        }
                    } else {
                        painter.text(px(mm.0, mm.1), align, txt, font.clone(), colour);
                        if *gras {
                            painter.text(px(mm.0 + 0.35, mm.1), align, txt, font, colour);
                        }
                    }
                }
            }
        }
    }

    /// Schéma géométrique (v1.3+) dans l'aperçu : pièces calculées
    /// par ShObj::draw_schema (zones d'abord, objets, textes en haut).
    fn dessine_schema(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let pieces = ShObj::draw_schema(&self.page, &self.schema);
        self.dessine_pieces(painter, page_rect, ppm, &pieces);
    }

    fn dessine_stats(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        for s in &self.stats {
            self.dessine_pieces(painter, page_rect, ppm, &s.draw_list(&self.page));
        }
        for b in &self.boites {
            self.dessine_pieces(painter, page_rect, ppm, &b.draw_list(&self.page));
        }
        for s in &self.suites {
            self.dessine_pieces(painter, page_rect, ppm, &s.draw_list(&self.page));
        }
        for s2 in &self.serie2 {
            self.dessine_pieces(painter, page_rect, ppm, &s2.draw_list(&self.page));
        }
        for a in &self.arbres {
            self.dessine_pieces(painter, page_rect, ppm, &a.draw_list(&self.page));
        }
        for sm in &self.simus {
            self.dessine_pieces(painter, page_rect, ppm, &sm.draw_list(&self.page));
        }
    }

    /// Dessine les tableaux (aperçu GUI : segments + textes).
    fn dessine_tableaux(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        for tabl in &self.tableaux {
            if !tabl.dessiner {
                continue;
            }
            let ct = Color32::from_rgb(
                tabl.couleur_traits[0],
                tabl.couleur_traits[1],
                tabl.couleur_traits[2],
            );
            let cx = Color32::from_rgb(
                tabl.couleur_textes[0],
                tabl.couleur_textes[1],
                tabl.couleur_textes[2],
            );
            let px = |x: f64, y: f64| {
                Pos2::new(
                    page_rect.left() + (tabl.x_mm + x) as f32 * ppm,
                    page_rect.top() + (tabl.y_mm + y) as f32 * ppm,
                )
            };
            for piece in tab::pieces(tabl) {
                match piece {
                    Piece::Ligne { x0, y0, x1, y1, w } => {
                        painter.line_segment(
                            [px(x0, y0), px(x1, y1)],
                            Stroke::new((w as f32 * ppm).clamp(1.0, 4.0), ct),
                        );
                    }
                    Piece::Texte {
                        x,
                        y,
                        size,
                        txt,
                        italique: _,
                    } => {
                        // ancre bas-gauche ≈ ligne de base + jambage
                        painter.text(
                            px(x, y + 0.28 * size),
                            Align2::LEFT_BOTTOM,
                            txt,
                            FontId::proportional(size as f32 * ppm),
                            cx,
                        );
                    }
                }
            }
        }
    }

    fn dessine_grille(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let minor = Color32::from_rgb(219, 234, 245);
        let major = Color32::from_rgb(179, 207, 227);
        // mineure : tous les 5 mm
        let pas = (PAS_MM_F32 * ppm).max(3.0);
        let mut x = page_rect.left();
        while x <= page_rect.right() + 0.5 {
            painter.line_segment(
                [
                    Pos2::new(x, page_rect.top()),
                    Pos2::new(x, page_rect.bottom()),
                ],
                Stroke::new(1.0_f32, minor),
            );
            x += pas;
        }
        let mut y = page_rect.top();
        while y <= page_rect.bottom() + 0.5 {
            painter.line_segment(
                [
                    Pos2::new(page_rect.left(), y),
                    Pos2::new(page_rect.right(), y),
                ],
                Stroke::new(1.0_f32, minor),
            );
            y += pas;
        }
        // majeures : une unité (ou une décade)
        let (xlo, xhi) = self.page.x_range();
        let (ylo, yhi) = self.page.y_range();
        for k in self.page.majors(xlo, xhi, self.page.log_x) {
            let mx = self.page.mm_x(k);
            if !mx.is_finite() {
                continue;
            }
            let px = page_rect.left() + (mx as f32) * ppm;
            if px > page_rect.left() + 0.5 && px < page_rect.right() - 0.5 {
                painter.line_segment(
                    [
                        Pos2::new(px, page_rect.top()),
                        Pos2::new(px, page_rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, major),
                );
            }
        }
        for k in self.page.majors(ylo, yhi, self.page.log_y) {
            let my = self.page.mm_y(k);
            if !my.is_finite() {
                continue;
            }
            let py = page_rect.top() + (my as f32) * ppm;
            if py > page_rect.top() + 0.5 && py < page_rect.bottom() - 0.5 {
                painter.line_segment(
                    [
                        Pos2::new(page_rect.left(), py),
                        Pos2::new(page_rect.right(), py),
                    ],
                    Stroke::new(1.0_f32, major),
                );
            }
        }
    }

    fn dessine_axes(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let black = Color32::from_rgb(26, 26, 26);
        let gray = Color32::from_rgb(70, 70, 80);
        let yax = self.page.mm_y(0.0);
        let xax = self.page.mm_x(0.0);
        let has_y_axis = xax.is_finite() && xax >= 0.0 && xax <= self.page.width_mm;
        let has_x_axis = yax.is_finite() && yax >= 0.0 && yax <= self.page.height_mm;

        if has_x_axis {
            let y = page_rect.top() + (yax as f32) * ppm;
            painter.line_segment(
                [
                    Pos2::new(page_rect.left(), y),
                    Pos2::new(page_rect.right(), y),
                ],
                Stroke::new(1.5_f32, black),
            );
            let tip = Pos2::new(page_rect.right() - 1.0, y);
            painter.line_segment(
                [tip, Pos2::new(tip.x - 9.0, tip.y - 4.0)],
                Stroke::new(1.5_f32, black),
            );
            painter.line_segment(
                [tip, Pos2::new(tip.x - 9.0, tip.y + 4.0)],
                Stroke::new(1.5_f32, black),
            );
        }
        if has_y_axis {
            let x = page_rect.left() + (xax as f32) * ppm;
            painter.line_segment(
                [
                    Pos2::new(x, page_rect.top()),
                    Pos2::new(x, page_rect.bottom()),
                ],
                Stroke::new(1.5_f32, black),
            );
            let tip = Pos2::new(x, page_rect.top() + 1.0);
            painter.line_segment(
                [tip, Pos2::new(tip.x - 4.0, tip.y + 9.0)],
                Stroke::new(1.5_f32, black),
            );
            painter.line_segment(
                [tip, Pos2::new(tip.x + 4.0, tip.y + 9.0)],
                Stroke::new(1.5_f32, black),
            );
        }

        // graduations et labels
        let (xlo, xhi) = self.page.x_range();
        let (ylo, yhi) = self.page.y_range();
        let majors_x = self.page.majors(xlo, xhi, self.page.log_x);
        let majors_y = self.page.majors(ylo, yhi, self.page.log_y);
        let label_x = majors_x.len() <= 2 || {
            let a = majors_x.first().copied().unwrap_or(0.0);
            let b = majors_x.last().copied().unwrap_or(0.0);
            ((self.page.mm_x(b) - self.page.mm_x(a)).abs() as f32 / (majors_x.len().max(1) as f32)
                * ppm)
                > 26.0
        };
        let label_y = majors_y.len() <= 2 || {
            let a = majors_y.first().copied().unwrap_or(0.0);
            let b = majors_y.last().copied().unwrap_or(0.0);
            ((self.page.mm_y(b) - self.page.mm_y(a)).abs() as f32 / (majors_y.len().max(1) as f32)
                * ppm)
                > 26.0
        };

        if has_x_axis {
            let yax_px = page_rect.top() + (yax as f32) * ppm;
            for &k in &majors_x {
                let mx = self.page.mm_x(k);
                if !mx.is_finite() {
                    continue;
                }
                let px = page_rect.left() + (mx as f32) * ppm;
                if px <= page_rect.left() + 1.0 || px >= page_rect.right() - 1.0 {
                    continue;
                }
                painter.line_segment(
                    [Pos2::new(px, yax_px - 4.0), Pos2::new(px, yax_px + 4.0)],
                    Stroke::new(1.0_f32, black),
                );
                if label_x && k.abs() > 1e-12 {
                    let txt = if self.page.log_x {
                        format!("10^{}", fmt_pow(k))
                    } else {
                        fmt_label(k)
                    };
                    painter.text(
                        Pos2::new(px, yax_px + 8.0),
                        Align2::CENTER_TOP,
                        txt,
                        FontId::proportional(10.0),
                        gray,
                    );
                }
            }
        }
        if has_y_axis {
            let xax_px = page_rect.left() + (xax as f32) * ppm;
            for &k in &majors_y {
                let my = self.page.mm_y(k);
                if !my.is_finite() {
                    continue;
                }
                let py = page_rect.top() + (my as f32) * ppm;
                if py <= page_rect.top() + 1.0 || py >= page_rect.bottom() - 1.0 {
                    continue;
                }
                painter.line_segment(
                    [Pos2::new(xax_px - 4.0, py), Pos2::new(xax_px + 4.0, py)],
                    Stroke::new(1.0_f32, black),
                );
                if label_y && k.abs() > 1e-12 {
                    let txt = if self.page.log_y {
                        format!("10^{}", fmt_pow(k))
                    } else {
                        fmt_label(k)
                    };
                    painter.text(
                        Pos2::new(xax_px - 6.0, py),
                        Align2::RIGHT_CENTER,
                        txt,
                        FontId::proportional(10.0),
                        gray,
                    );
                }
            }
        }
    }

    /// Dessine les annotations : aires hachurées (remplissage translucide +
    /// trame diagonale 45°), tangentes (segment + point de tangence) et
    /// points (marqueur + coordonnées).
    fn dessine_annots(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let to_px = |mm: (f64, f64)| {
            Pos2::new(
                page_rect.min.x + mm.0 as f32 * ppm,
                page_rect.min.y + mm.1 as f32 * ppm,
            )
        };

        // aires hachurées
        for a in &self.annots {
            if let AnnotDraw::Integrale {
                path,
                label,
                label_mm,
                color,
                ..
            } = a
            {
                let col = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], 42);
                // remplissage : ruban vertical (quad par échantillon consécutif)
                let samples = if path.len() >= 3 {
                    &path[1..path.len() - 1]
                } else {
                    &[][..]
                };
                if samples.len() >= 2 {
                    let axis_y = path[0].1;
                    let mut mesh = egui::Mesh::default();
                    for &(mx, my) in samples {
                        mesh.colored_vertex(to_px((mx, axis_y)), col);
                        mesh.colored_vertex(to_px((mx, my)), col);
                    }
                    let n = samples.len();
                    for i in 0..n - 1 {
                        let (a0, b0) = (2 * i, 2 * i + 1);
                        let (a1, b1) = (2 * i + 2, 2 * i + 3);
                        mesh.add_triangle(a0 as u32, b0 as u32, b1 as u32);
                        mesh.add_triangle(a0 as u32, b1 as u32, a1 as u32);
                    }
                    painter.add(egui::Shape::Mesh(mesh));
                }
                // trame diagonale (45°), même pas qu'en export (1,8 mm)
                let hatch_col = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], 170);
                for ((x0, y0), (x1, y1)) in annot::hatch_segments(path, 1.8) {
                    painter.line_segment(
                        [to_px((x0, y0)), to_px((x1, y1))],
                        Stroke::new(1.0_f32, hatch_col),
                    );
                }
                // valeur de l'aire
                painter.text(
                    to_px(*label_mm) - Vec2::new(0.0, 5.0),
                    Align2::CENTER_BOTTOM,
                    format!("∫ ≈ {label}"),
                    FontId::proportional(11.0),
                    Color32::from_rgb(color[0], color[1], color[2]),
                );
            }
        }

        // tangentes puis points
        for a in &self.annots {
            match a {
                AnnotDraw::Tangente {
                    x0,
                    y0,
                    x1,
                    y1,
                    mm,
                    label,
                    color,
                    ..
                } => {
                    let col = Color32::from_rgb(color[0], color[1], color[2]);
                    painter.line_segment(
                        [to_px((*x0, *y0)), to_px((*x1, *y1))],
                        Stroke::new(1.5_f32, col),
                    );
                    let c = to_px(*mm);
                    painter.circle_filled(c, 5.0, Color32::WHITE);
                    painter.circle_stroke(c, 5.0, Stroke::new(2.0_f32, col));
                    painter.text(
                        c + Vec2::new(8.0, -6.0),
                        Align2::LEFT_BOTTOM,
                        label.as_str(),
                        FontId::proportional(11.0),
                        col,
                    );
                }
                AnnotDraw::Point {
                    mm, label, color, ..
                } => {
                    let col = Color32::from_rgb(color[0], color[1], color[2]);
                    let c = to_px(*mm);
                    painter.circle_filled(c, 5.0, Color32::WHITE);
                    painter.circle_stroke(c, 5.0, Stroke::new(2.0_f32, col));
                    painter.text(
                        c + Vec2::new(8.0, -6.0),
                        Align2::LEFT_BOTTOM,
                        label.as_str(),
                        FontId::proportional(11.0),
                        col,
                    );
                }
                AnnotDraw::PointParticulier {
                    couleur,
                    cotes,
                    tangente,
                    normale,
                    fleche,
                    nom,
                    ..
                } => {
                    let col = Color32::from_rgb(couleur[0], couleur[1], couleur[2]);
                    for seg in cotes {
                        for sh in egui::Shape::dashed_line(
                            &[to_px((seg.x0, seg.y0)), to_px((seg.x1, seg.y1))],
                            Stroke::new((annot::COTE_EPAISSEUR as f32 * ppm).clamp(1.0, 4.0), col),
                            (1.8 * ppm).max(2.0),
                            (1.2 * ppm).max(1.5),
                        ) {
                            painter.add(sh);
                        }
                    }
                    for seg in tangente.iter().chain(normale.iter()) {
                        painter.line_segment(
                            [to_px((seg.x0, seg.y0)), to_px((seg.x1, seg.y1))],
                            Stroke::new(
                                (annot::TANGENTE_EPAISSEUR as f32 * ppm).clamp(0.7, 4.0),
                                col,
                            ),
                        );
                    }
                    if let Some(fl) = fleche {
                        let (dx, dy) = (fl.x1 - fl.x0, fl.y1 - fl.y0);
                        let len = (dx * dx + dy * dy).sqrt();
                        if len > 1e-9 {
                            let (ux, uy) = (dx / len, dy / len);
                            let a = (fl.x0 + ux * fl.tete, fl.y0 + uy * fl.tete);
                            let b = (fl.x1 - ux * fl.tete, fl.y1 - uy * fl.tete);
                            for sh in egui::Shape::dashed_line(
                                &[to_px(a), to_px(b)],
                                Stroke::new(
                                    (annot::FLECHE_EPAISSEUR as f32 * ppm).clamp(1.0, 5.0),
                                    col,
                                ),
                                (2.2 * ppm).max(3.0),
                                (1.4 * ppm).max(2.0),
                            ) {
                                painter.add(sh);
                            }
                            let ang = 25.0f32.to_radians();
                            for (bx, by, vx, vy) in [
                                (fl.x0, fl.y0, ux as f32, uy as f32),
                                (fl.x1, fl.y1, -ux as f32, -uy as f32),
                            ] {
                                for sg in [1.0f32, -1.0] {
                                    let (c, sn) = (ang.cos(), ang.sin() * sg);
                                    let rx = vx * c - vy * sn;
                                    let ry = vx * sn + vy * c;
                                    painter.line_segment(
                                        [
                                            to_px((bx, by)),
                                            to_px((
                                                bx + rx as f64 * fl.tete,
                                                by + ry as f64 * fl.tete,
                                            )),
                                        ],
                                        Stroke::new(
                                            (annot::FLECHE_EPAISSEUR as f32 * ppm).clamp(1.0, 5.0),
                                            col,
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    if let Some(txt) = nom {
                        let size = (txt.taille as f32 * ppm).max(4.0);
                        let font = match txt.famille {
                            annot::PoliceFamille::Mono => FontId::monospace(size),
                            _ => FontId::proportional(size),
                        };
                        let mut job = egui::text::LayoutJob::default();
                        job.append(
                            &txt.txt,
                            0.0,
                            egui::TextFormat {
                                font_id: font,
                                color: Color32::from_rgb(
                                    txt.couleur[0],
                                    txt.couleur[1],
                                    txt.couleur[2],
                                ),
                                italics: txt.italique,
                                ..Default::default()
                            },
                        );
                        let galley = painter.layout_job(job);
                        let mut pos = to_px(txt.mm);
                        pos.x -= match txt.ancre {
                            annot::Ancre::Start => 0.0,
                            annot::Ancre::Middle => galley.size().x / 2.0,
                            annot::Ancre::End => galley.size().x,
                        };
                        pos.y -= 0.8 * size;
                        let color =
                            Color32::from_rgb(txt.couleur[0], txt.couleur[1], txt.couleur[2]);
                        painter.galley(pos, galley.clone(), color);
                        if txt.gras {
                            painter.galley(pos + Vec2::new(1.0, 0.0), galley, color);
                        }
                    }
                }
                AnnotDraw::Integrale { .. } => {}
            }
        }
    }

    /// Systèmes d'inéquations (man. p. 80-81) dans l'aperçu :
    /// hachures 45° puis frontières.
    fn dessine_ineqs(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        for s in &self.ineqs {
            if !s.visible {
                continue;
            }
            let color = Color32::from_rgb(s.color[0], s.color[1], s.color[2]);
            let stroke = Stroke::new((crate::ineq::TRAIT_MM as f32 * 0.8).max(0.35), color);
            for ((x0, y0), (x1, y1)) in crate::ineq::hachures(&self.page, s) {
                painter.line_segment(
                    [
                        Pos2::new(
                            page_rect.min.x + x0 as f32 * ppm,
                            page_rect.min.y + y0 as f32 * ppm,
                        ),
                        Pos2::new(
                            page_rect.min.x + x1 as f32 * ppm,
                            page_rect.min.y + y1 as f32 * ppm,
                        ),
                    ],
                    stroke,
                );
            }
            let stroke_b = Stroke::new((0.6 * ppm).max(1.2), color);
            for ((x0, y0), (x1, y1)) in crate::ineq::frontieres(&self.page, s) {
                painter.line_segment(
                    [
                        Pos2::new(
                            page_rect.min.x + x0 as f32 * ppm,
                            page_rect.min.y + y0 as f32 * ppm,
                        ),
                        Pos2::new(
                            page_rect.min.x + x1 as f32 * ppm,
                            page_rect.min.y + y1 as f32 * ppm,
                        ),
                    ],
                    stroke_b,
                );
            }
        }
    }

    fn dessine_courbes(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let expanded = page_rect.expand(60.0);
        for (i, curve) in self.curves.iter().enumerate() {
            if !curve.visible {
                continue;
            }
            let Ok(tr) = &self.poly[i] else { continue };
            // progression d'une famille fp(x) (man. p. 26, options 1-2)
            // : seules les courbes déjà tracées sont affichées (+ la
            // courbe courante par tranches en progression fine) ; les
            // étiquettes restent masquées pendant l'animation
            let anim = self.famille_anim.as_ref().filter(|a| a.curve == *curve);
            for (k, poly) in tr.polys.iter().enumerate() {
                let frac = if let Some(a) = anim {
                    if k < a.prochain {
                        1.0
                    } else if a.fine && k == a.prochain {
                        a.frac
                    } else {
                        break;
                    }
                } else {
                    1.0
                };
                // couleur par polyligne : palette de la famille (man.
                // p. 26), sinon la couleur de la courbe
                let cc = tr.couleurs.get(k).copied().unwrap_or(curve.color);
                let stroke = Stroke::new(
                    curve.thickness.max(0.5),
                    Color32::from_rgb(cc[0], cc[1], cc[2]),
                );
                // en progression fine, la courbe en cours n'est tracée
                // qu'à la fraction `frac` de ses points
                let nkeep = if frac >= 1.0 {
                    poly.len()
                } else {
                    (((frac as f64) * poly.len() as f64).ceil() as usize).min(poly.len())
                };
                if nkeep < 2 {
                    continue;
                }
                let mut pts: Vec<Pos2> = Vec::with_capacity(nkeep);
                for &(mx, my) in poly.iter().take(nkeep) {
                    let p = Pos2::new(
                        page_rect.min.x + (mx as f32) * ppm,
                        page_rect.min.y + (my as f32) * ppm,
                    );
                    if !p.x.is_finite() || !p.y.is_finite() {
                        continue;
                    }
                    if !expanded.contains(p) {
                        if pts.len() >= 2 {
                            painter.add(egui::Shape::line(std::mem::take(&mut pts), stroke));
                        } else {
                            pts.clear();
                        }
                        continue;
                    }
                    pts.push(p);
                }
                if pts.len() >= 2 {
                    painter.add(egui::Shape::line(pts, stroke));
                }
            }
            // étiquettes « valeurs de p » (man. p. 26) : ancre
            // haut-centre, hauteur 2,6 mm comme dans les exports
            if anim.is_none() {
                for e in &tr.etiquettes {
                    let pos = Pos2::new(
                        page_rect.min.x + (e.mm.0 as f32) * ppm,
                        page_rect.min.y + (e.mm.1 as f32) * ppm,
                    );
                    if !pos.x.is_finite() || !pos.y.is_finite() || !expanded.contains(pos) {
                        continue;
                    }
                    painter.text(
                        pos,
                        Align2::CENTER_TOP,
                        &e.txt,
                        FontId::proportional(2.6 * ppm),
                        Color32::from_rgb(e.couleur[0], e.couleur[1], e.couleur[2]),
                    );
                }
            }
        }
    }

    /// Droites par équation réduite (man. p. 25) dans l'aperçu.
    fn dessine_droites(&self, painter: &egui::Painter, page_rect: Rect, ppm: f32) {
        let px = |x: f64, y: f64| {
            Pos2::new(
                page_rect.min.x + x as f32 * ppm,
                page_rect.min.y + y as f32 * ppm,
            )
        };
        for d in &self.droites {
            let Ok(forme) = droite::analyse(&d.eq) else {
                continue;
            };
            if d.visible {
                let color = Color32::from_rgb(d.color[0], d.color[1], d.color[2]);
                let stroke = Stroke::new((d.thickness.max(0.1) * 0.3).max(0.2).max(0.7), color);
                for poly in droite::polys(&self.page, &forme, d.style) {
                    for seg in poly.windows(2) {
                        painter
                            .line_segment([px(seg[0].0, seg[0].1), px(seg[1].0, seg[1].1)], stroke);
                    }
                }
            }
            if d.afficher_eq {
                let Some(l) = droite::libelle(&self.page, &forme, &d.eq) else {
                    continue;
                };
                let color = Color32::from_rgb(d.color[0], d.color[1], d.color[2]);
                let taille = ((droite::TAILLE_EQ * ppm as f64) as f32).max(4.0);
                let font = FontId::proportional(taille);
                if l.verticale {
                    // lecture bas → haut depuis l'ancre (comme le texte
                    // vertical du raster) ; la rotation se fait autour
                    // du point d'ancrage
                    let galley = painter.layout_no_wrap(l.txt.clone(), font, color);
                    let mut sh = egui::epaint::TextShape::new(px(l.mm.0, l.mm.1), galley, color);
                    sh.angle = -std::f32::consts::FRAC_PI_2;
                    painter.add(sh);
                } else {
                    painter.text(px(l.mm.0, l.mm.1), Align2::RIGHT_TOP, &l.txt, font, color);
                }
            }
        }
    }
}

/// Durées de la progression d'une famille fp(x) (man. p. 26) : une
/// courbe toutes les 90 ms (« progression ») ; une tranche de points
/// toutes les 25 ms (« progression fine »).
const DUREE_COURBE: Duration = Duration::from_millis(90);
const DUREE_TRANCHE: Duration = Duration::from_millis(25);

const PAS_MM_F32: f32 = 5.0;

/// Libellé d'une position du nom de point (man. p. 82).
fn libelle_position(t: &i18n::T, p: annot::PositionNom) -> &'static str {
    match p {
        annot::PositionNom::HautGauche => t.pt_pos_hg,
        annot::PositionNom::Haut => t.pt_pos_h,
        annot::PositionNom::HautDroite => t.pt_pos_hd,
        annot::PositionNom::Gauche => t.pt_pos_g,
        annot::PositionNom::Centre => t.pt_pos_c,
        annot::PositionNom::Droite => t.pt_pos_d,
        annot::PositionNom::BasGauche => t.pt_pos_bg,
        annot::PositionNom::Bas => t.pt_pos_b,
        annot::PositionNom::BasDroite => t.pt_pos_bd,
    }
}

/// Libellé d'une famille de police du nom de point.
fn libelle_police(t: &i18n::T, f: annot::PoliceFamille) -> &'static str {
    match f {
        annot::PoliceFamille::Serif => t.pt_police_serif,
        annot::PoliceFamille::Sans => t.pt_police_sans,
        annot::PoliceFamille::Mono => t.pt_police_mono,
    }
}

fn fmt_label(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.2}")
    }
}

fn fmt_pow(v: f64) -> i64 {
    v.log10().round() as i64
}

impl eframe::App for SqApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let cols = (ctx.input(|i| i.screen_rect.width()) / 2.0).max(64.0) as usize;
        self.refresh(cols);
        // progression d'une famille fp(x) (man. p. 26, options 1-2) :
        // avancer l'animation, l'abandonner si la courbe a disparu ou
        // quand toutes les courbes sont tracées, et redemander une
        // frame tant qu'elle tourne
        if let Some(anim) = &mut self.famille_anim {
            if anim.dernier.elapsed()
                >= if anim.fine {
                    DUREE_TRANCHE
                } else {
                    DUREE_COURBE
                }
            {
                anim.dernier = Instant::now();
                if anim.fine {
                    anim.frac += 0.08;
                    if anim.frac >= 1.0 {
                        anim.frac = 0.0;
                        anim.prochain += 1;
                    }
                } else {
                    anim.prochain += 1;
                }
            }
        }
        if let Some(anim) = &self.famille_anim {
            let ncourbes = self
                .curves
                .iter()
                .position(|c| *c == anim.curve)
                .and_then(|i| self.poly.get(i))
                .and_then(|r| r.as_ref().ok())
                .map(|tr| tr.polys.len());
            let finie = match ncourbes {
                None => true,
                Some(n) => anim.prochain >= n,
            };
            if finie {
                self.famille_anim = None;
            } else {
                ctx.request_repaint_after(DUREE_TRANCHE);
            }
        }
        self.panneau_lateral(ctx);
        egui::CentralPanel::default().show(ctx, |ui| self.zone_dessin(ui));
        self.fenetre_tableau(ctx);
        self.fenetre_genere(ctx);
        self.fenetre_stat(ctx);
        self.fenetre_suite(ctx);
        self.fenetre_serie2(ctx);
        self.fenetre_arbre(ctx);
        self.fenetre_simulation(ctx);
        self.fenetre_calculs(ctx);
        self.fenetre_point(ctx);
        self.fenetre_point_schema(ctx);
        self.fenetre_bezier(ctx);
        self.fenetre_schema_objet(ctx);
        self.fenetre_preferences(ctx);
        self.fenetre_table(ctx);
        self.fenetre_integration(ctx);
        // sauvegarde automatique si nécessaire
        if self.dirty {
            let s = Session {
                version: 1,
                page: self.page,
                curves: self.curves.clone(),
                lang: self.lang,
                points: self.points.clone(),
                tangentes: self.tangentes.clone(),
                integrales: self.integrales.clone(),
                tableaux: self.tableaux.clone(),
                stats: self.stats.clone(),
                boites: self.boites.clone(),
                suites: self.suites.clone(),
                serie2: self.serie2.clone(),
                arbres: self.arbres.clone(),
                simus: self.simus.clone(),
                schema: self.schema.clone(),
                droites: self.droites.clone(),
                ineqs: self.ineqs.clone(),
                tables: self.tables.clone(),
            };
            if session::save(&s).is_ok() {
                self.dirty = false;
            }
        }
    }
}

// ==================================================================
// Schéma (v1.5) : helpers de la fenêtre d'édition générique
// ==================================================================

/// Fabrique d'un outil du schéma (bouton → objet par défaut).
type OutilSch = (&'static str, fn() -> ShObj);

/// Nature courante d'un objet pour le tampon d'édition des sommets.
fn sch_objet_kind(o: &ShObj) -> u8 {
    match o {
        ShObj::Seg(_) => 0,
        ShObj::Vec(_) => 1,
        ShObj::Dro(_) => 2,
        ShObj::Demi(_) => 3,
        ShObj::Cer(_) => 4,
        ShObj::Ell(_) => 5,
        ShObj::Pgn(g) => match &g.def {
            PgnDef::Noms { .. } => 6,
            PgnDef::Regulier { .. } => 7,
            PgnDef::Parallelogramme { .. } => 8,
            PgnDef::Predefini { .. } => 9,
        },
        ShObj::Ang(_) => 10,
        ShObj::Zon(_) => 11,
        ShObj::Txt(_) => 12,
        ShObj::Pt(_) | ShObj::Bez(_) => 13,
        ShObj::Con(_) => 14,
        ShObj::Tex(_) => 15,
        ShObj::Rap(_) => 16,
    }
}

/// Contenu initial du tampon des sommets nommés d'un objet.
fn sch_noms_source(o: &ShObj) -> String {
    match o {
        ShObj::Zon(z) => z.sommets.join(" ; "),
        ShObj::Pgn(g) => match &g.def {
            PgnDef::Noms { sommets } => sommets.join(" ; "),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

fn nom_nature(n: PresetPoly, t: &i18n::T) -> &'static str {
    match n {
        PresetPoly::Isocele => t.sch_nat_isocele,
        PresetPoly::Equilateral => t.sch_nat_equi,
        PresetPoly::RectEnA => t.sch_nat_recten,
        PresetPoly::Carre => t.sch_nat_carre,
        PresetPoly::Rectangle => t.sch_nat_recta,
        PresetPoly::Losange => t.sch_nat_losange,
        PresetPoly::Pentagone => t.sch_nat_penta,
        PresetPoly::Hexagone => t.sch_nat_hexa,
        PresetPoly::Octogone => t.sch_nat_octa,
    }
}

/// Champ texte d'un nom de point.
fn champ_nom(ui: &mut Ui, lbl: &'static str, v: &mut String, largeur: f32, maj: &mut bool) {
    ui.label(lbl);
    let r = ui.add(TextEdit::singleline(v).desired_width(largeur));
    *maj |= r.changed();
}

/// Liste des extrémités (rien / flèche / rond).
fn ui_extremite(ui: &mut Ui, id: &str, e: &mut Extremite, t: &i18n::T, maj: &mut bool) {
    let label = match *e {
        Extremite::Nu => t.sch_ext_nu,
        Extremite::Fleche => t.sch_ext_fleche,
        Extremite::Rond => t.sch_ext_rond,
    };
    ComboBox::from_id_salt(id)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (k, lbl) in [
                (Extremite::Nu, t.sch_ext_nu),
                (Extremite::Fleche, t.sch_ext_fleche),
                (Extremite::Rond, t.sch_ext_rond),
            ] {
                if ui.selectable_label(*e == k, lbl).clicked() {
                    *e = k;
                    *maj = true;
                }
            }
        });
}

/// Style de trait (plein / pointillé).
fn ui_style(ui: &mut Ui, id: &str, st: &mut TraitStyle, t: &i18n::T, maj: &mut bool) {
    let label = match *st {
        TraitStyle::Plein => t.sch_plein,
        TraitStyle::Pointille => t.sch_pointille,
    };
    ComboBox::from_id_salt(id)
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (k, lbl) in [
                (TraitStyle::Plein, t.sch_plein),
                (TraitStyle::Pointille, t.sch_pointille),
            ] {
                if ui.selectable_label(*st == k, lbl).clicked() {
                    *st = k;
                    *maj = true;
                }
            }
        });
}

fn editeur_segment(ui: &mut Ui, s: &mut Segment, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &s.def {
        SegDef::DeuxPoints { .. } => 0,
        SegDef::Mediane { .. } => 1,
        SegDef::Hauteur { .. } => 2,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_seg_def")
            .selected_text(match defnum {
                0 => t.sch_def_2pts,
                1 => t.sch_seg_med,
                _ => t.sch_seg_haut,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [
                    (0u8, t.sch_def_2pts),
                    (1, t.sch_seg_med),
                    (2, t.sch_seg_haut),
                ] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(s.def, SegDef::DeuxPoints { .. }) => {
            s.def = SegDef::DeuxPoints {
                a: String::new(),
                b: String::new(),
            };
            *maj = true;
        }
        1 if !matches!(s.def, SegDef::Mediane { .. }) => {
            s.def = SegDef::Mediane {
                tri: Default::default(),
                de: 0,
            };
            *maj = true;
        }
        2 if !matches!(s.def, SegDef::Hauteur { .. }) => {
            s.def = SegDef::Hauteur {
                tri: Default::default(),
                de: 0,
            };
            *maj = true;
        }
        _ => {}
    }
    match &mut s.def {
        SegDef::DeuxPoints { a, b } => {
            ui.horizontal(|ui| {
                champ_nom(ui, t.sch_depart, a, 40.0, maj);
                champ_nom(ui, t.sch_vers, b, 40.0, maj);
            });
        }
        SegDef::Mediane { tri, de } | SegDef::Hauteur { tri, de } => {
            ui.horizontal(|ui| {
                ui.label(t.sch_tri);
                for le in tri.iter_mut() {
                    let r = ui.add(TextEdit::singleline(le).desired_width(28.0));
                    *maj |= r.changed();
                }
            });
            ui.horizontal(|ui| {
                ui.label(t.sch_depart);
                ComboBox::from_id_salt("sch_seg_de")
                    .selected_text(format!("S{}", *de + 1))
                    .show_ui(ui, |ui| {
                        for k in 0..3usize {
                            if ui
                                .selectable_label(*de == k, format!("S{}", k + 1))
                                .clicked()
                            {
                                *de = k;
                                *maj = true;
                            }
                        }
                    });
            });
        }
    }
    ui.horizontal(|ui| {
        ui.label(t.sch_extr);
        ui_extremite(ui, "sch_seg_deb", &mut s.debut, t, maj);
        ui_extremite(ui, "sch_seg_fin", &mut s.fin, t, maj);
        ui_style(ui, "sch_seg_style", &mut s.style, t, maj);
    });
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut s.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut s.epaisseur).speed(0.1))
            .changed();
    });
}

fn editeur_vecteur(ui: &mut Ui, v: &mut Vecteur, t: &i18n::T, maj: &mut bool) {
    ui.horizontal(|ui| {
        champ_nom(ui, t.sch_nom, &mut v.nom, 60.0, maj);
        *maj |= ui
            .checkbox(&mut v.afficher_nom, t.sch_afficher_nom)
            .changed();
    });
    ui.horizontal(|ui| {
        champ_nom(ui, t.sch_depart, &mut v.depart, 40.0, maj);
        champ_nom(ui, t.sch_vers, &mut v.vers, 40.0, maj);
    });
    if v.vers.is_empty() {
        ui.horizontal(|ui| {
            ui.label("u :");
            *maj |= ui.add(DragValue::new(&mut v.u).speed(0.1)).changed();
            ui.label("v :");
            *maj |= ui.add(DragValue::new(&mut v.v).speed(0.1)).changed();
        });
    }
    ui.horizontal(|ui| {
        *maj |= ui.checkbox(&mut v.dessiner, t.sch_dessiner).changed();
    });
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut v.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut v.epaisseur).speed(0.1))
            .changed();
    });
}

fn editeur_droite(ui: &mut Ui, d: &mut Droite, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &d.def {
        DroDef::PtDir {
            dir: DirSpec::DeuxPoints { .. },
            ..
        } => 0,
        DroDef::PtDir {
            dir: DirSpec::Vecteur { .. },
            ..
        } => 1,
        DroDef::PtNorm {
            dir: DirSpec::DeuxPoints { .. },
            ..
        } => 2,
        DroDef::PtNorm {
            dir: DirSpec::Vecteur { .. },
            ..
        } => 3,
        DroDef::Parallele { .. } => 4,
        DroDef::Perpendiculaire { .. } => 5,
        DroDef::Mediatrice { .. } => 6,
        DroDef::Bissectrice { .. } => 7,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_dro_def")
            .selected_text(match defnum {
                0 => t.sch_def_2pts,
                1 => t.sch_def_vec,
                2 => t.sch_def_norm2,
                3 => t.sch_def_normv,
                4 => t.sch_def_parl,
                5 => t.sch_def_perp,
                6 => t.sch_def_med,
                _ => t.sch_def_bis,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [
                    (0u8, t.sch_def_2pts),
                    (1, t.sch_def_vec),
                    (2, t.sch_def_norm2),
                    (3, t.sch_def_normv),
                    (4, t.sch_def_parl),
                    (5, t.sch_def_perp),
                    (6, t.sch_def_med),
                    (7, t.sch_def_bis),
                ] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    if !matches!(
        (&d.def, defnum),
        (
            DroDef::PtDir {
                dir: DirSpec::DeuxPoints { .. },
                ..
            },
            0
        ) | (
            DroDef::PtDir {
                dir: DirSpec::Vecteur { .. },
                ..
            },
            1
        ) | (
            DroDef::PtNorm {
                dir: DirSpec::DeuxPoints { .. },
                ..
            },
            2
        ) | (
            DroDef::PtNorm {
                dir: DirSpec::Vecteur { .. },
                ..
            },
            3
        ) | (DroDef::Parallele { .. }, 4)
            | (DroDef::Perpendiculaire { .. }, 5)
            | (DroDef::Mediatrice { .. }, 6)
            | (DroDef::Bissectrice { .. }, 7)
    ) {
        d.def = match defnum {
            0 => DroDef::PtDir {
                pt: String::new(),
                dir: DirSpec::DeuxPoints {
                    a: String::new(),
                    b: String::new(),
                },
            },
            1 => DroDef::PtDir {
                pt: String::new(),
                dir: DirSpec::Vecteur { u: 1.0, v: 0.0 },
            },
            2 => DroDef::PtNorm {
                pt: String::new(),
                dir: DirSpec::DeuxPoints {
                    a: String::new(),
                    b: String::new(),
                },
            },
            3 => DroDef::PtNorm {
                pt: String::new(),
                dir: DirSpec::Vecteur { u: 1.0, v: 0.0 },
            },
            4 => DroDef::Parallele {
                pt: String::new(),
                de: String::new(),
            },
            5 => DroDef::Perpendiculaire {
                pt: String::new(),
                de: String::new(),
            },
            6 => DroDef::Mediatrice {
                a: String::new(),
                b: String::new(),
            },
            _ => DroDef::Bissectrice {
                tri: Default::default(),
            },
        };
        *maj = true;
    }
    let est_parall = matches!(&d.def, DroDef::Parallele { .. });
    match &mut d.def {
        DroDef::PtDir { pt, dir } | DroDef::PtNorm { pt, dir } => match dir {
            DirSpec::DeuxPoints { a, b } => {
                ui.horizontal(|ui| {
                    champ_nom(ui, t.sch_depart, pt, 40.0, maj);
                    champ_nom(ui, "A :", a, 40.0, maj);
                    champ_nom(ui, "B :", b, 40.0, maj);
                });
            }
            DirSpec::Vecteur { u, v } => {
                ui.horizontal(|ui| {
                    champ_nom(ui, t.sch_depart, pt, 40.0, maj);
                    ui.label("u :");
                    *maj |= ui.add(DragValue::new(u).speed(0.1)).changed();
                    ui.label("v :");
                    *maj |= ui.add(DragValue::new(v).speed(0.1)).changed();
                });
            }
        },
        DroDef::Parallele { pt, de } | DroDef::Perpendiculaire { pt, de } => {
            ui.horizontal(|ui| {
                champ_nom(ui, t.sch_depart, pt, 40.0, maj);
            });
            ui.horizontal(|ui| {
                let lbl = if est_parall {
                    t.sch_def_parl
                } else {
                    t.sch_def_perp
                };
                champ_nom(ui, lbl, de, 60.0, maj);
            });
        }
        DroDef::Mediatrice { a, b } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
            });
        }
        DroDef::Bissectrice { tri } => {
            ui.horizontal(|ui| {
                ui.label(t.sch_def_bis);
                for le in tri.iter_mut() {
                    let r = ui.add(TextEdit::singleline(le).desired_width(28.0));
                    *maj |= r.changed();
                }
            });
        }
    }
    ui.horizontal(|ui| {
        champ_nom(ui, t.sch_nom, &mut d.nom, 60.0, maj);
        ui_style(ui, "sch_dro_style", &mut d.style, t, maj);
    });
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut d.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut d.epaisseur).speed(0.1))
            .changed();
    });
}

fn editeur_demi(ui: &mut Ui, d: &mut DemiDroite, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &d.def {
        DemiDef::Point { .. } => 0,
        DemiDef::Vecteur { .. } => 1,
        DemiDef::Angle { .. } => 2,
    };
    ui.horizontal(|ui| {
        champ_nom(ui, t.sch_origine, &mut d.origine, 40.0, maj);
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_demi_def")
            .selected_text(match defnum {
                0 => t.sch_def_pt,
                1 => t.sch_def_vec,
                _ => t.sch_deg,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [(0u8, t.sch_def_pt), (1, t.sch_def_vec), (2, t.sch_deg)] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(d.def, DemiDef::Point { .. }) => {
            d.def = DemiDef::Point { dir: String::new() };
            *maj = true;
        }
        1 if !matches!(d.def, DemiDef::Vecteur { .. }) => {
            d.def = DemiDef::Vecteur { u: 1.0, v: 0.0 };
            *maj = true;
        }
        2 if !matches!(d.def, DemiDef::Angle { .. }) => {
            d.def = DemiDef::Angle { deg: 45.0 };
            *maj = true;
        }
        _ => {}
    }
    match &mut d.def {
        DemiDef::Point { dir } => {
            champ_nom(ui, t.sch_def_pt, dir, 40.0, maj);
        }
        DemiDef::Vecteur { u, v } => {
            ui.horizontal(|ui| {
                ui.label("u :");
                *maj |= ui.add(DragValue::new(u).speed(0.1)).changed();
                ui.label("v :");
                *maj |= ui.add(DragValue::new(v).speed(0.1)).changed();
            });
        }
        DemiDef::Angle { deg } => {
            ui.horizontal(|ui| {
                *maj |= ui.add(DragValue::new(deg).speed(1.0)).changed();
            });
        }
    }
    ui.horizontal(|ui| {
        ui_style(ui, "sch_demi_style", &mut d.style, t, maj);
    });
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut d.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut d.epaisseur).speed(0.1))
            .changed();
    });
}

fn editeur_cercle(ui: &mut Ui, c: &mut Cercle, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &c.def {
        CerDef::CentreRayon { .. } => 0,
        CerDef::CentrePoint { .. } => 1,
        CerDef::Diametral { .. } => 2,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_cer_def")
            .selected_text(match defnum {
                0 => t.sch_cer_cr,
                1 => t.sch_cer_cp,
                _ => t.sch_cer_diam,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [(0u8, t.sch_cer_cr), (1, t.sch_cer_cp), (2, t.sch_cer_diam)] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(c.def, CerDef::CentreRayon { .. }) => {
            c.def = CerDef::CentreRayon {
                c: String::new(),
                r: 1.0,
            };
            *maj = true;
        }
        1 if !matches!(c.def, CerDef::CentrePoint { .. }) => {
            c.def = CerDef::CentrePoint {
                c: String::new(),
                p: String::new(),
            };
            *maj = true;
        }
        2 if !matches!(c.def, CerDef::Diametral { .. }) => {
            c.def = CerDef::Diametral {
                a: String::new(),
                b: String::new(),
            };
            *maj = true;
        }
        _ => {}
    }
    match &mut c.def {
        CerDef::CentreRayon { c: ctr, r } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "C :", ctr, 40.0, maj);
                ui.label(t.sch_rayon);
                *maj |= ui.add(DragValue::new(r).speed(0.05)).changed();
            });
        }
        CerDef::CentrePoint { c: ctr, p } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "C :", ctr, 40.0, maj);
                champ_nom(ui, "P :", p, 40.0, maj);
            });
        }
        CerDef::Diametral { a, b } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
            });
        }
    }
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut c.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut c.epaisseur).speed(0.1))
            .changed();
        let mut on = c.remplir.is_some();
        if ui.checkbox(&mut on, t.sch_remplir).changed() {
            c.remplir = on.then_some([250, 220, 160]);
            *maj = true;
        }
        if let Some(fill) = &mut c.remplir {
            *maj |= ui.color_edit_button_srgb(fill).changed();
        }
    });
}

fn editeur_ellipse(ui: &mut Ui, e: &mut Ellipse, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &e.def {
        EllDef::CentreAxes { .. } => 0,
        EllDef::Rectangle { .. } => 1,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_ell_def")
            .selected_text(if defnum == 0 {
                t.sch_ell_ca
            } else {
                t.sch_ell_rect
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [(0u8, t.sch_ell_ca), (1, t.sch_ell_rect)] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(e.def, EllDef::CentreAxes { .. }) => {
            e.def = EllDef::CentreAxes {
                c: String::new(),
                rx: 1.0,
                ry: 0.5,
            };
            *maj = true;
        }
        1 if !matches!(e.def, EllDef::Rectangle { .. }) => {
            e.def = EllDef::Rectangle {
                a: String::new(),
                b: String::new(),
            };
            *maj = true;
        }
        _ => {}
    }
    match &mut e.def {
        EllDef::CentreAxes { c: ctr, rx, ry } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "C :", ctr, 40.0, maj);
                ui.label("rx :");
                *maj |= ui.add(DragValue::new(rx).speed(0.05)).changed();
                ui.label("ry :");
                *maj |= ui.add(DragValue::new(ry).speed(0.05)).changed();
            });
        }
        EllDef::Rectangle { a, b } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
            });
        }
    }
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut e.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut e.epaisseur).speed(0.1))
            .changed();
        let mut on = e.remplir.is_some();
        if ui.checkbox(&mut on, t.sch_remplir).changed() {
            e.remplir = on.then_some([220, 250, 210]);
            *maj = true;
        }
        if let Some(fill) = &mut e.remplir {
            *maj |= ui.color_edit_button_srgb(fill).changed();
        }
    });
}

fn editeur_polygone(ui: &mut Ui, g: &mut Polygone, t: &i18n::T, maj: &mut bool, txt: &mut String) {
    let _ = txt; // tampon géré ci-dessous pour les sommets nommés
    let mut defnum = match &g.def {
        PgnDef::Noms { .. } => 0,
        PgnDef::Regulier { .. } => 1,
        PgnDef::Parallelogramme { .. } => 2,
        PgnDef::Predefini { .. } => 3,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_pgn_def")
            .selected_text(match defnum {
                0 => t.sch_pgn_noms,
                1 => t.sch_pgn_reg,
                2 => t.sch_pgn_parall,
                _ => t.sch_pgn_predef,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [
                    (0u8, t.sch_pgn_noms),
                    (1, t.sch_pgn_reg),
                    (2, t.sch_pgn_parall),
                    (3, t.sch_pgn_predef),
                ] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(g.def, PgnDef::Noms { .. }) => {
            g.def = PgnDef::Noms { sommets: vec![] };
            *maj = true;
        }
        1 if !matches!(g.def, PgnDef::Regulier { .. }) => {
            g.def = PgnDef::Regulier {
                a: String::new(),
                b: String::new(),
                n: 5,
            };
            *maj = true;
        }
        2 if !matches!(g.def, PgnDef::Parallelogramme { .. }) => {
            g.def = PgnDef::Parallelogramme {
                a: String::new(),
                b: String::new(),
                c: String::new(),
            };
            *maj = true;
        }
        3 if !matches!(g.def, PgnDef::Predefini { .. }) => {
            g.def = PgnDef::Predefini {
                nature: PresetPoly::Carre,
                a: String::new(),
                b: String::new(),
                h: 1.0,
            };
            *maj = true;
        }
        _ => {}
    }
    match &mut g.def {
        PgnDef::Noms { sommets } => {
            if ui
                .add(TextEdit::singleline(txt).desired_width(180.0))
                .changed()
            {
                *sommets = txt
                    .split(';')
                    .map(|n| n.trim().to_string())
                    .filter(|n| !n.is_empty())
                    .collect();
                *maj = true;
            }
        }
        PgnDef::Regulier { a, b, n } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
                ui.label("n :");
                *maj |= ui.add(DragValue::new(n).speed(1).range(3..=24)).changed();
            });
        }
        PgnDef::Parallelogramme { a, b, c } => {
            ui.horizontal(|ui| {
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
                champ_nom(ui, "C :", c, 40.0, maj);
            });
        }
        PgnDef::Predefini { nature, a, b, h } => {
            ui.horizontal(|ui| {
                ComboBox::from_id_salt("sch_pgn_nat")
                    .selected_text(nom_nature(*nature, t))
                    .show_ui(ui, |ui| {
                        for k in [
                            PresetPoly::Isocele,
                            PresetPoly::Equilateral,
                            PresetPoly::RectEnA,
                            PresetPoly::Carre,
                            PresetPoly::Rectangle,
                            PresetPoly::Losange,
                            PresetPoly::Pentagone,
                            PresetPoly::Hexagone,
                            PresetPoly::Octogone,
                        ] {
                            if ui
                                .selectable_label(*nature == k, nom_nature(k, t))
                                .clicked()
                            {
                                *nature = k;
                                *maj = true;
                            }
                        }
                    });
                champ_nom(ui, "A :", a, 40.0, maj);
                champ_nom(ui, "B :", b, 40.0, maj);
            });
            ui.horizontal(|ui| {
                ui.label("h :");
                *maj |= ui.add(DragValue::new(h).speed(0.05)).changed();
            });
        }
    }
    ui.horizontal(|ui| {
        *maj |= ui.checkbox(&mut g.sommets, t.sch_sommets_dessin).changed();
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut g.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut g.epaisseur).speed(0.1))
            .changed();
        let mut on = g.remplir.is_some();
        if ui.checkbox(&mut on, t.sch_remplir).changed() {
            g.remplir = on.then_some([250, 220, 160]);
            *maj = true;
        }
        if let Some(fill) = &mut g.remplir {
            *maj |= ui.color_edit_button_srgb(fill).changed();
        }
    });
}

fn editeur_angle(ui: &mut Ui, a: &mut Angle, t: &i18n::T, maj: &mut bool) {
    ui.horizontal(|ui| {
        champ_nom(ui, "S :", &mut a.sommet, 40.0, maj);
        champ_nom(ui, "A :", &mut a.a, 40.0, maj);
        champ_nom(ui, "B :", &mut a.b, 40.0, maj);
    });
    ui.horizontal(|ui| {
        ui.label(t.sch_rayon);
        *maj |= ui.add(DragValue::new(&mut a.rayon).speed(0.05)).changed();
        ui.label(RichText::new("(0 : auto)").weak().small());
    });
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut a.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut a.epaisseur).speed(0.1))
            .changed();
    });
}

fn editeur_zone(ui: &mut Ui, z: &mut Zone, t: &i18n::T, maj: &mut bool, txt: &mut String) {
    ui.label(t.sch_sommets);
    if ui
        .add(TextEdit::singleline(txt).desired_width(180.0))
        .changed()
    {
        z.sommets = txt
            .split(';')
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .collect();
        *maj = true;
    }
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut z.couleur).changed();
    });
}

fn editeur_texte(ui: &mut Ui, tx: &mut TexteSchema, t: &i18n::T, maj: &mut bool) {
    ui.horizontal(|ui| {
        ui.label("x :");
        *maj |= ui.add(DragValue::new(&mut tx.x).speed(0.1)).changed();
        ui.label("y :");
        *maj |= ui.add(DragValue::new(&mut tx.y).speed(0.1)).changed();
    });
    champ_nom(ui, t.sch_txt_lbl, &mut tx.texte, 180.0, maj);
    ui.horizontal(|ui| {
        ui.label(t.sch_taille);
        *maj |= ui.add(DragValue::new(&mut tx.taille).speed(0.05)).changed();
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut tx.couleur).changed();
    });
    ui.horizontal(|ui| {
        *maj |= ui.checkbox(&mut tx.gras, t.sch_gras).changed();
        *maj |= ui.checkbox(&mut tx.italique, t.sch_italique).changed();
        *maj |= ui.checkbox(&mut tx.vertical, t.sch_vertical).changed();
        *maj |= ui.checkbox(&mut tx.souligne, t.sch_souligne).changed();
    });
    ui.horizontal(|ui| {
        // arrière-plan (man. p. 39) : case à cocher + couleur
        let mut on = tx.fond.is_some();
        if ui.checkbox(&mut on, t.sch_fond).changed() {
            tx.fond = on.then_some([250, 220, 160]);
            *maj = true;
        }
        if let Some(f) = &mut tx.fond {
            *maj |= ui.color_edit_button_srgb(f).changed();
        }
    });
}

/// Expression LaTeX (v1.6) : code (préfixe `4$`, \blue, \frac, \sqrt,
/// ^ …_), position (baseline), couleur (man. p. 41-43).
/// Rapporteur trigonométrique ou géométrique (man. p. 87-88) :
/// genre lycée/collège, rayon 40..100 mm, graduations en degrés et
/// radians, quadrillage intérieur, cercle trigonométrique simple,
/// valeurs remarquables ; collège : demi-cercle ou cercle entier.
fn editeur_rapporteur(ui: &mut Ui, r: &mut Rapporteur, t: &i18n::T, maj: &mut bool) {
    ui.horizontal(|ui| {
        ui.label("x :");
        *maj |= ui.add(DragValue::new(&mut r.c[0]).speed(0.5)).changed();
        ui.label("y :");
        *maj |= ui.add(DragValue::new(&mut r.c[1]).speed(0.5)).changed();
        ui.label(t.sch_rap_rayon);
        let avant = r.rayon;
        *maj |= ui
            .add(egui::Slider::new(&mut r.rayon, 40.0..=100.0))
            .changed();
        if r.rayon != avant {
            r.rayon = r.rayon.clamp(40.0, 100.0);
        }
    });
    let lycee0 = r.genre == GenreRap::Lycee;
    let mut genre = r.genre;
    ui.horizontal(|ui| {
        ui.label(t.sch_rap_genre);
        ComboBox::from_id_salt("sch_rap_genre")
            .selected_text(if lycee0 {
                t.sch_rap_lycee
            } else {
                t.sch_rap_college
            })
            .show_ui(ui, |ui| {
                if ui.selectable_label(lycee0, t.sch_rap_lycee).clicked() && !lycee0 {
                    genre = GenreRap::Lycee;
                }
                if ui.selectable_label(!lycee0, t.sch_rap_college).clicked() && lycee0 {
                    genre = GenreRap::College;
                }
            });
    });
    if genre != r.genre {
        r.genre = genre;
        *maj = true;
    }
    // options du lycée (trigonométrique)
    if r.genre == GenreRap::Lycee {
        *maj |= ui.checkbox(&mut r.degres, t.sch_rap_degres).changed();
        *maj |= ui.checkbox(&mut r.radians, t.sch_rap_radians).changed();
        *maj |= ui
            .checkbox(&mut r.quadrillage, t.sch_rap_quadrillage)
            .changed();
        *maj |= ui
            .checkbox(&mut r.cercle_trigo, t.sch_rap_cercle_trigo)
            .changed();
        *maj |= ui.checkbox(&mut r.valeurs, t.sch_rap_valeurs).changed();
    } else {
        // options du collège (géométrique)
        *maj |= ui.checkbox(&mut r.degres, t.sch_rap_degres).changed();
        *maj |= ui.checkbox(&mut r.demi, t.sch_rap_demi).changed();
    }
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut r.couleur).changed();
    });
}

fn editeur_tex(ui: &mut Ui, x: &mut TexSchema, t: &i18n::T, maj: &mut bool) {
    ui.horizontal(|ui| {
        ui.label("x :");
        *maj |= ui.add(DragValue::new(&mut x.x).speed(0.1)).changed();
        ui.label("y :");
        *maj |= ui.add(DragValue::new(&mut x.y).speed(0.1)).changed();
    });
    ui.label(t.sch_tex_aide);
    champ_nom(ui, t.sch_tex_lbl, &mut x.code, 320.0, maj);
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut x.couleur).changed();
    });
}

/// Conique (v1.6) : définition par foyer + directrice + excentricité,
/// ou par l'équation cartésienne ax² + bxy + cy² + dx + ey + f = 0 ;
/// options de traçage des éléments caractéristiques (man. p. 35-37).
fn editeur_conique(ui: &mut Ui, c: &mut Conique, t: &i18n::T, maj: &mut bool) {
    let mut defnum = match &c.def {
        ConDef::FoyerDirectrice { .. } => 0,
        ConDef::Cartesienne { .. } => 1,
    };
    ui.horizontal(|ui| {
        ui.label(t.sch_def);
        ComboBox::from_id_salt("sch_con_def")
            .selected_text(match defnum {
                0 => t.sch_con_geo,
                _ => t.sch_con_cart,
            })
            .show_ui(ui, |ui| {
                for (k, lbl) in [(0u8, t.sch_con_geo), (1, t.sch_con_cart)] {
                    if ui.selectable_label(defnum == k, lbl).clicked() && k != defnum {
                        defnum = k;
                    }
                }
            });
    });
    match defnum {
        0 if !matches!(c.def, ConDef::FoyerDirectrice { .. }) => {
            c.def = ConDef::FoyerDirectrice {
                foyer: String::new(),
                directrice: Directrice::DeuxPoints {
                    a: String::new(),
                    b: String::new(),
                },
                e: 1.0,
            };
            *maj = true;
        }
        1 if !matches!(c.def, ConDef::Cartesienne { .. }) => {
            c.def = ConDef::Cartesienne {
                a: 1.0,
                b: 0.0,
                c: 1.0,
                d: 0.0,
                e: 0.0,
                f: -4.0,
            };
            *maj = true;
        }
        _ => {}
    }
    match &mut c.def {
        ConDef::FoyerDirectrice {
            foyer,
            directrice,
            e,
        } => {
            champ_nom(ui, t.sch_con_foyer, foyer, 40.0, maj);
            ui.horizontal(|ui| {
                ui.label(t.sch_con_dir);
                let mut dnum = match directrice {
                    Directrice::Droite { .. } => 0,
                    Directrice::DeuxPoints { .. } => 1,
                };
                ComboBox::from_id_salt("sch_con_dir")
                    .selected_text(match dnum {
                        0 => t.sch_con_dro,
                        _ => t.sch_con_deuxpts,
                    })
                    .show_ui(ui, |ui| {
                        for (k, lbl) in [(0u8, t.sch_con_dro), (1, t.sch_con_deuxpts)] {
                            if ui.selectable_label(dnum == k, lbl).clicked() && k != dnum {
                                dnum = k;
                            }
                        }
                    });
                match dnum {
                    0 if !matches!(directrice, Directrice::Droite { .. }) => {
                        *directrice = Directrice::Droite { nom: String::new() };
                        *maj = true;
                    }
                    1 if !matches!(directrice, Directrice::DeuxPoints { .. }) => {
                        *directrice = Directrice::DeuxPoints {
                            a: String::new(),
                            b: String::new(),
                        };
                        *maj = true;
                    }
                    _ => {}
                }
                match directrice {
                    Directrice::Droite { nom } => {
                        champ_nom(ui, " :", nom, 40.0, maj);
                    }
                    Directrice::DeuxPoints { a, b } => {
                        champ_nom(ui, "(", a, 40.0, maj);
                        champ_nom(ui, ",", b, 40.0, maj);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(t.sch_con_exc);
                *maj |= ui.add(DragValue::new(e).speed(0.05)).changed();
            });
        }
        ConDef::Cartesienne { a, b, c, d, e, f } => {
            egui::Grid::new("sch_con_cart")
                .num_columns(2)
                .spacing([8.0, 4.0])
                .show(ui, |ui| {
                    for (lbl, v) in [("a", a), ("b", b), ("c", c), ("d", d), ("e", e), ("f", f)] {
                        ui.label(format!("{} :", lbl));
                        *maj |= ui.add(DragValue::new(v).speed(0.05)).changed();
                        ui.end_row();
                    }
                });
            ui.label(RichText::new(t.sch_con_formule).weak().small());
        }
    }
    ui.horizontal(|ui| {
        ui.label(t.couleur);
        *maj |= ui.color_edit_button_srgb(&mut c.couleur).changed();
        ui.label(t.sch_ep);
        *maj |= ui
            .add(DragValue::new(&mut c.epaisseur).speed(0.1))
            .changed();
    });
    ui.label(t.sch_con_opts);
    ui.horizontal_wrapped(|ui| {
        *maj |= ui.checkbox(&mut c.centre, t.sch_con_centre).changed();
        *maj |= ui.checkbox(&mut c.foyers, t.sch_con_foyers).changed();
        *maj |= ui
            .checkbox(&mut c.directrices, t.sch_con_directrices)
            .changed();
        *maj |= ui.checkbox(&mut c.axes, t.sch_con_axes).changed();
        *maj |= ui.checkbox(&mut c.sommets, t.sch_con_sommets).changed();
        *maj |= ui
            .checkbox(&mut c.asymptotes, t.sch_con_asymptotes)
            .changed();
    });
}
