use crate::{compiler, executer, svg};

/// Points d'arrivée des traits, arrondis.
fn dessiner(source: &str) -> Vec<(i64, i64)> {
    let traits = executer(&compiler(source).unwrap()).unwrap();
    traits.iter().map(|(_, (x, y))| (x.round() as i64, y.round() as i64)).collect()
}

#[test]
fn dessine_un_carre() {
    assert_eq!(dessiner("repete 4 [ avance 100 droite 90 ]"), [(0, 100), (100, 100), (100, 0), (0, 0)]);
}

#[test]
fn recule_tourne_a_gauche_et_leve_le_crayon() {
    assert_eq!(dessiner("gauche 90 avance 10 leve recule 30 baisse recule 5"), [(-10, 0), (25, 0)]);
}

#[test]
fn respecte_les_priorites() {
    assert_eq!(dessiner("avance 2 + 3 * 4 - (1 + 1) avance -6 / 2"), [(0, 12), (0, 9)]);
}

#[test]
fn appelle_des_procedures_definies_plus_loin() {
    assert_eq!(dessiner("marche 3 4\npour marche :a :b\n  avance :a * 10 + :b\nfin"), [(0, 34)]);
}

#[test]
fn garde_les_parametres_dans_les_boucles_et_la_recursion() {
    let source = "pour f :n si :n > 0 [ repete 2 [ avance :n ] f :n - 1 avance :n ] fin f 2";
    assert_eq!(dessiner(source), [(0, 2), (0, 4), (0, 5), (0, 6), (0, 7), (0, 9)]);
}

#[test]
fn ignore_commentaires_et_boucles_vides() {
    assert_eq!(dessiner("# rien\nrepete 0 [ avance 1 ] avance 2 ; fin"), [(0, 2)]);
}

#[test]
fn refuse_une_source_mal_ecrite() {
    for source in [
        "avance", "avance :x", "danse 3", "repete 4 avance 1", "repete 4 [ avance 1", "avance (1", "]", "avance 1 @",
        "pour f avance 1", "pour", "pour f fin pour f fin", "pour avance fin", "pour f :a :a fin", "fin", "si 1 [ ]",
        "pour f :a fin f", "avance 99999999999", "pour f pour g fin", "avance 12abc",
    ] {
        assert!(compiler(source).is_err(), "{source}");
    }
    assert!(compiler(&"repete 1 [ ".repeat(10_000)).is_err());
    assert!(compiler(&format!("avance {}1", "(".repeat(10_000))).is_err());
}

#[test]
fn indique_la_ligne_de_l_erreur() {
    assert!(compiler("avance 1\n\ndanse 3").unwrap_err().starts_with("ligne 3 "));
}

#[test]
fn arrete_les_programmes_sans_fin() {
    for source in ["pour f f fin f", "repete 2000000000 [ droite 1 ]", "repete 1000000 [ avance 1 ]", "avance 1 / 0"] {
        assert!(executer(&compiler(source).unwrap()).is_err(), "{source}");
    }
}

#[test]
fn ne_plante_sur_aucun_binaire_abime() {
    let binaire = compiler("pour f :n si :n > 0 [ avance :n f :n - 1 ] fin repete 3 [ f 4 droite 90 ]").unwrap();
    for i in 0..binaire.len() {
        let _ = executer(&binaire[..i]);
        for valeur in [0, 1, 2, 11, 14, 16, 17, 18, 127, 255] {
            let mut abime = binaire.clone();
            abime[i] = valeur;
            let _ = executer(&abime);
        }
    }
}

#[test]
fn cadre_le_dessin() {
    let dessin = svg(&executer(&compiler("avance 100").unwrap()).unwrap());
    assert!(dessin.contains("viewBox=\"-10.00 -110.00 20.00 120.00\""), "{dessin}");
}
