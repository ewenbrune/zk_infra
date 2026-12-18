//! Mini-langage : des fonctions sur des entiers, et des tests « expression == expression ».
//! Le même code tourne dans la zkVM et dans les tests ordinaires.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Ce que la preuve rend public. Le code et les tests, eux, restent secrets.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Public {
    pub hash_code: [u8; 32],
    pub hash_tests: [u8; 32],
    pub tests_reussis: u32,
}

const PROFONDEUR_MAX: u32 = 64;

struct Fonction<'a> {
    parametres: Vec<&'a str>,
    corps: &'a str,
}

type Programme<'a> = BTreeMap<&'a str, Fonction<'a>>;

/// Exécute tous les tests ; renvoie leur nombre, ou la première erreur.
pub fn executer_tests(code: &str, tests: &str) -> Result<u32, String> {
    let programme = lire_programme(code)?;
    let mut reussis = 0;
    for ligne in lignes(tests) {
        let (gauche, droite) = ligne.split_once("==").ok_or(format!("test sans == : {ligne}"))?;
        let obtenu = evaluer(gauche, &programme, &BTreeMap::new(), 0)?;
        let attendu = evaluer(droite, &programme, &BTreeMap::new(), 0)?;
        if obtenu != attendu {
            return Err(format!("échec : {ligne} (obtenu {obtenu})"));
        }
        reussis += 1;
    }
    if reussis == 0 {
        return Err("aucun test".into());
    }
    Ok(reussis)
}

fn lignes(texte: &str) -> impl Iterator<Item = &str> {
    texte.lines().map(|l| l.split('#').next().unwrap().trim()).filter(|l| !l.is_empty())
}

fn lire_programme(code: &str) -> Result<Programme<'_>, String> {
    let mut programme = Programme::new();
    for ligne in lignes(code) {
        let erreur = || format!("fonction mal écrite : {ligne}");
        let (entete, corps) = ligne.split_once('=').ok_or_else(erreur)?;
        let entete = entete.trim().strip_prefix("fn ").ok_or_else(erreur)?;
        let (nom, reste) = entete.split_once('(').ok_or_else(erreur)?;
        let parametres = reste.trim().strip_suffix(')').ok_or_else(erreur)?;
        let parametres = parametres.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        if programme.insert(nom.trim(), Fonction { parametres, corps }).is_some() {
            return Err(format!("fonction définie deux fois : {nom}"));
        }
    }
    Ok(programme)
}

fn evaluer(
    expression: &str,
    programme: &Programme,
    variables: &BTreeMap<&str, i64>,
    profondeur: u32,
) -> Result<i64, String> {
    if profondeur > PROFONDEUR_MAX {
        return Err("trop d'appels imbriqués".into());
    }
    let mut lecteur = Lecteur { reste: expression, programme, variables, profondeur };
    let valeur = lecteur.somme()?;
    match lecteur.suivant() {
        None => Ok(valeur),
        Some(c) => Err(format!("caractère inattendu : {c}")),
    }
}

struct Lecteur<'a> {
    reste: &'a str,
    programme: &'a Programme<'a>,
    variables: &'a BTreeMap<&'a str, i64>,
    profondeur: u32,
}

impl<'a> Lecteur<'a> {
    fn suivant(&mut self) -> Option<char> {
        self.reste = self.reste.trim_start();
        self.reste.chars().next()
    }

    fn avancer(&mut self, attendu: char) -> bool {
        let trouve = self.suivant() == Some(attendu);
        if trouve {
            self.reste = &self.reste[attendu.len_utf8()..];
        }
        trouve
    }

    fn prendre(&mut self, garder: fn(char) -> bool) -> &'a str {
        let fin = self.reste.find(|c| !garder(c)).unwrap_or(self.reste.len());
        let (mot, reste) = self.reste.split_at(fin);
        self.reste = reste;
        mot
    }

    fn somme(&mut self) -> Result<i64, String> {
        let mut total = self.produit()?;
        loop {
            let suite = if self.avancer('+') {
                let droite = self.produit()?;
                total.checked_add(droite)
            } else if self.avancer('-') {
                let droite = self.produit()?;
                total.checked_sub(droite)
            } else {
                return Ok(total);
            };
            total = suite.ok_or("nombre trop grand")?;
        }
    }

    fn produit(&mut self) -> Result<i64, String> {
        let mut total = self.atome()?;
        loop {
            let suite = if self.avancer('*') {
                let droite = self.atome()?;
                total.checked_mul(droite)
            } else if self.avancer('/') {
                let droite = self.atome()?;
                total.checked_div(droite)
            } else {
                return Ok(total);
            };
            total = suite.ok_or("nombre trop grand ou division par zéro")?;
        }
    }

    fn atome(&mut self) -> Result<i64, String> {
        match self.suivant() {
            Some('-') => {
                self.avancer('-');
                self.atome()?.checked_neg().ok_or("nombre trop grand".into())
            }
            Some('(') => {
                self.avancer('(');
                let valeur = self.somme()?;
                self.avancer(')').then_some(valeur).ok_or("parenthèse non fermée".into())
            }
            Some(c) if c.is_ascii_digit() => {
                self.prendre(|c| c.is_ascii_digit()).parse().map_err(|_| "nombre trop grand".into())
            }
            Some(c) if c.is_alphabetic() || c == '_' => {
                let nom = self.prendre(|c| c.is_alphanumeric() || c == '_');
                if self.avancer('(') {
                    self.appel(nom)
                } else {
                    self.variables.get(nom).copied().ok_or(format!("variable inconnue : {nom}"))
                }
            }
            _ => Err("expression incomplète".into()),
        }
    }

    fn appel(&mut self, nom: &str) -> Result<i64, String> {
        let fonction = self.programme.get(nom).ok_or(format!("fonction inconnue : {nom}"))?;
        let mut arguments = Vec::new();
        if !self.avancer(')') {
            loop {
                arguments.push(self.somme()?);
                if self.avancer(')') {
                    break;
                }
                if !self.avancer(',') {
                    return Err("parenthèse non fermée".into());
                }
            }
        }
        if arguments.len() != fonction.parametres.len() {
            return Err(format!("mauvais nombre d'arguments pour {nom}"));
        }
        let variables = fonction.parametres.iter().copied().zip(arguments).collect();
        evaluer(fonction.corps, self.programme, &variables, self.profondeur + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::executer_tests;

    const CODE: &str = "fn tva(ht) = ht * 20 / 100  # arrondi vers zéro\nfn prix_ttc(ht) = ht + tva(ht)";

    #[test]
    fn compte_les_tests_reussis() {
        assert_eq!(executer_tests(CODE, "prix_ttc(100) == 120\n\nprix_ttc(0) == 0"), Ok(2));
    }

    #[test]
    fn respecte_les_priorites() {
        assert_eq!(executer_tests("", "2 + 3 * 4 == 14\n(2 + 3) * 4 == 20\n10 - 3 - 2 == 5\n-3 + 5 == 2"), Ok(4));
    }

    #[test]
    fn refuse_un_test_faux() {
        assert!(executer_tests(CODE, "prix_ttc(100) == 100").is_err());
    }

    #[test]
    fn refuse_l_absence_de_tests() {
        assert!(executer_tests(CODE, "# rien ici\n").is_err());
    }

    #[test]
    fn refuse_sans_planter() {
        for tests in ["f(1) == 1", "1 / 0 == 0", "(1 == 1", "1 2 == 1", "tva() == 0", "9223372036854775807 + 1 == 0", "1"] {
            assert!(executer_tests(CODE, tests).is_err(), "{tests}");
        }
        assert!(executer_tests("fn f(x) = f(x)", "f(1) == 1").is_err());
    }
}
