//! Compile une source Logo en binaire, en une passe ; les appels sont reliés à la fin.

use crate::{op, ENTETE};
use std::collections::BTreeMap;

const IMBRICATION_MAX: u32 = 50;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Jeton<'a> {
    Nombre(i32),
    Mot(&'a str),
    Variable(&'a str),
    Signe(char),
}

struct Procedure {
    parametres: u8,
    adresse: Option<u32>,
}

struct Compilateur<'a> {
    jetons: Vec<(Jeton<'a>, usize)>,
    position: usize,
    binaire: Vec<u8>,
    procedures: BTreeMap<&'a str, Procedure>,
    /// Paramètres de la procédure en cours.
    variables: Vec<&'a str>,
    /// Emplacements à compléter avec l'adresse d'une procédure.
    appels: Vec<(usize, &'a str)>,
    imbrication: u32,
}

/// Renvoie le binaire, ou la première erreur avec sa ligne.
pub fn compiler(source: &str) -> Result<Vec<u8>, String> {
    let jetons = decouper(source)?;
    let procedures = recenser(&jetons)?;
    let mut c = Compilateur {
        jetons,
        position: 0,
        binaire: ENTETE.to_vec(),
        procedures,
        variables: Vec::new(),
        appels: Vec::new(),
        imbrication: 0,
    };
    c.programme().map_err(|erreur| format!("ligne {} : {erreur}", c.ligne()))?;
    Ok(c.binaire)
}

fn decouper(source: &str) -> Result<Vec<(Jeton<'_>, usize)>, String> {
    let mut jetons = Vec::new();
    for (numero, ligne) in source.lines().enumerate() {
        let mut reste = ligne.split(['#', ';']).next().unwrap().trim_start();
        while let Some(premier) = reste.chars().next() {
            let est_mot = |c: char| c.is_alphanumeric() || c == '_';
            let debut = if premier == ':' { 1 } else { 0 };
            let fin = reste[debut..].find(|c| !est_mot(c)).map_or(reste.len(), |i| i + debut);
            let mot = &reste[debut..fin];
            let (jeton, longueur) = match premier {
                '[' | ']' | '(' | ')' | '+' | '-' | '*' | '/' | '<' | '>' | '=' => (Jeton::Signe(premier), 1),
                ':' if !mot.is_empty() => (Jeton::Variable(mot), fin),
                c if c.is_ascii_digit() => {
                    let nombre = mot.parse().map_err(|_| format!("ligne {} : nombre incorrect : {mot}", numero + 1))?;
                    (Jeton::Nombre(nombre), fin)
                }
                c if est_mot(c) => (Jeton::Mot(mot), fin),
                c => return Err(format!("ligne {} : caractère inattendu : {c}", numero + 1)),
            };
            jetons.push((jeton, numero + 1));
            reste = reste[longueur..].trim_start();
        }
    }
    Ok(jetons)
}

/// Relève d'avance les procédures, pour pouvoir les appeler avant leur définition.
fn recenser<'a>(jetons: &[(Jeton<'a>, usize)]) -> Result<BTreeMap<&'a str, Procedure>, String> {
    let mut procedures = BTreeMap::new();
    for (i, (jeton, ligne)) in jetons.iter().enumerate() {
        if *jeton != Jeton::Mot("pour") {
            continue;
        }
        let Some((Jeton::Mot(nom), _)) = jetons.get(i + 1) else {
            return Err(format!("ligne {ligne} : nom de procédure attendu après pour"));
        };
        let parametres = jetons[i + 2..].iter().take_while(|(j, _)| matches!(j, Jeton::Variable(_))).count();
        let parametres = u8::try_from(parametres).map_err(|_| format!("ligne {ligne} : trop de paramètres"))?;
        if est_reserve(nom) || procedures.insert(*nom, Procedure { parametres, adresse: None }).is_some() {
            return Err(format!("ligne {ligne} : nom déjà pris : {nom}"));
        }
    }
    Ok(procedures)
}

fn est_reserve(mot: &str) -> bool {
    matches!(
        mot,
        "avance" | "av" | "recule" | "re" | "droite" | "dr" | "gauche" | "ga" | "leve" | "lc" | "baisse" | "bc"
            | "repete" | "si" | "pour" | "fin"
    )
}

impl<'a> Compilateur<'a> {
    fn ligne(&self) -> usize {
        let dernier = self.position.min(self.jetons.len()).saturating_sub(1);
        self.jetons.get(dernier).map_or(1, |(_, ligne)| *ligne)
    }

    fn voir(&self) -> Option<Jeton<'a>> {
        self.jetons.get(self.position).map(|(jeton, _)| *jeton)
    }

    fn prendre(&mut self) -> Option<Jeton<'a>> {
        let jeton = self.voir();
        self.position += 1;
        jeton
    }

    fn avancer(&mut self, signe: char) -> bool {
        let trouve = self.voir() == Some(Jeton::Signe(signe));
        self.position += trouve as usize;
        trouve
    }

    fn exiger(&mut self, signe: char) -> Result<(), String> {
        self.avancer(signe).then_some(()).ok_or(format!("{signe} attendu"))
    }

    /// Réserve la place d'une adresse, complétée plus tard par `relier`.
    fn adresse_a_venir(&mut self) -> usize {
        self.binaire.extend([0; 4]);
        self.binaire.len() - 4
    }

    fn relier(&mut self, emplacement: usize, adresse: u32) {
        self.binaire[emplacement..emplacement + 4].copy_from_slice(&adresse.to_le_bytes());
    }

    fn ici(&self) -> u32 {
        self.binaire.len() as u32
    }

    /// Instructions principales d'abord, en sautant les procédures, puis les procédures.
    fn programme(&mut self) -> Result<(), String> {
        let mut definitions = Vec::new();
        while let Some(jeton) = self.voir() {
            if jeton == Jeton::Mot("pour") {
                definitions.push(self.position);
                while !matches!(self.prendre(), Some(Jeton::Mot("fin"))) {
                    if self.voir().is_none() {
                        return Err("fin attendu".into());
                    }
                }
            } else {
                self.instruction()?;
            }
        }
        self.binaire.push(op::FIN);
        for position in definitions {
            self.position = position;
            self.procedure()?;
        }
        for (emplacement, nom) in std::mem::take(&mut self.appels) {
            let adresse = self.procedures[nom].adresse.ok_or(format!("procédure mal définie : {nom}"))?;
            self.relier(emplacement, adresse);
        }
        Ok(())
    }

    fn procedure(&mut self) -> Result<(), String> {
        self.prendre(); // pour
        let Some(Jeton::Mot(nom)) = self.prendre() else { return Err("nom attendu".into()) };
        self.variables.clear();
        while let Some(Jeton::Variable(variable)) = self.voir() {
            if self.variables.contains(&variable) {
                return Err(format!("paramètre en double : {variable}"));
            }
            self.variables.push(variable);
            self.position += 1;
        }
        let adresse = self.ici();
        self.procedures.get_mut(nom).ok_or("procédure inconnue")?.adresse = Some(adresse);
        while self.voir() != Some(Jeton::Mot("fin")) {
            self.instruction()?;
        }
        self.position += 1;
        self.binaire.push(op::RETOUR);
        Ok(())
    }

    fn instruction(&mut self) -> Result<(), String> {
        let Some(Jeton::Mot(mot)) = self.prendre() else { return Err("instruction attendue".into()) };
        match mot {
            "avance" | "av" => self.mouvement(op::AVANCE, false),
            "recule" | "re" => self.mouvement(op::AVANCE, true),
            "droite" | "dr" => self.mouvement(op::DROITE, false),
            "gauche" | "ga" => self.mouvement(op::DROITE, true),
            "leve" | "lc" => Ok(self.binaire.push(op::LEVE)),
            "baisse" | "bc" => Ok(self.binaire.push(op::BAISSE)),
            "repete" => {
                self.somme()?;
                let debut = self.ici();
                self.binaire.push(op::BOUCLE);
                let sortie = self.adresse_a_venir();
                self.bloc()?;
                self.binaire.push(op::SAUT);
                self.binaire.extend(debut.to_le_bytes());
                self.relier(sortie, self.ici());
                Ok(())
            }
            "si" => {
                self.condition()?;
                self.binaire.push(op::SAUT_SI_FAUX);
                let sortie = self.adresse_a_venir();
                self.bloc()?;
                self.relier(sortie, self.ici());
                Ok(())
            }
            "pour" | "fin" => Err(format!("{mot} mal placé")),
            nom => {
                let parametres = self.procedures.get(nom).ok_or(format!("instruction inconnue : {nom}"))?.parametres;
                for _ in 0..parametres {
                    self.somme()?;
                }
                self.binaire.push(op::APPEL);
                let emplacement = self.adresse_a_venir();
                self.appels.push((emplacement, nom));
                self.binaire.push(parametres);
                Ok(())
            }
        }
    }

    /// Reculer, c'est avancer de l'opposé ; gauche, c'est droite de l'opposé.
    fn mouvement(&mut self, operation: u8, oppose: bool) -> Result<(), String> {
        if oppose {
            self.nombre(0);
        }
        self.somme()?;
        if oppose {
            self.binaire.push(op::MOINS);
        }
        self.binaire.push(operation);
        Ok(())
    }

    fn bloc(&mut self) -> Result<(), String> {
        self.exiger('[')?;
        self.imbriquer(|c| {
            while !c.avancer(']') {
                c.instruction()?;
            }
            Ok(())
        })
    }

    /// Refuse une imbrication extrême, qui épuiserait la pile du compilateur.
    fn imbriquer(&mut self, suite: impl FnOnce(&mut Self) -> Result<(), String>) -> Result<(), String> {
        if self.imbrication == IMBRICATION_MAX {
            return Err("trop d'imbrications".into());
        }
        self.imbrication += 1;
        suite(self)?;
        self.imbrication -= 1;
        Ok(())
    }

    fn nombre(&mut self, valeur: i32) {
        self.binaire.push(op::POUSSE);
        self.binaire.extend(valeur.to_le_bytes());
    }

    fn condition(&mut self) -> Result<(), String> {
        self.somme()?;
        let comparaison = match self.prendre() {
            Some(Jeton::Signe('<')) => op::INFERIEUR,
            Some(Jeton::Signe('>')) => op::SUPERIEUR,
            Some(Jeton::Signe('=')) => op::EGAL,
            _ => return Err("comparaison attendue : <, > ou =".into()),
        };
        self.somme()?;
        self.binaire.push(comparaison);
        Ok(())
    }

    fn somme(&mut self) -> Result<(), String> {
        self.operations(&[('+', op::PLUS), ('-', op::MOINS)], Self::produit)
    }

    fn produit(&mut self) -> Result<(), String> {
        self.operations(&[('*', op::FOIS), ('/', op::DIVISE)], Self::atome)
    }

    fn operations(&mut self, signes: &[(char, u8)], terme: fn(&mut Self) -> Result<(), String>) -> Result<(), String> {
        terme(self)?;
        while let Some((_, operation)) = signes.iter().find(|(signe, _)| self.voir() == Some(Jeton::Signe(*signe))) {
            self.position += 1;
            terme(self)?;
            self.binaire.push(*operation);
        }
        Ok(())
    }

    fn atome(&mut self) -> Result<(), String> {
        match self.prendre() {
            Some(Jeton::Nombre(valeur)) => Ok(self.nombre(valeur)),
            Some(Jeton::Variable(nom)) => {
                let numero = self.variables.iter().position(|v| *v == nom).ok_or(format!("variable inconnue : {nom}"))?;
                self.binaire.extend([op::CHARGE, numero as u8]);
                Ok(())
            }
            Some(Jeton::Signe('-')) => {
                self.nombre(0);
                self.imbriquer(Self::atome)?;
                Ok(self.binaire.push(op::MOINS))
            }
            Some(Jeton::Signe('(')) => {
                self.imbriquer(Self::somme)?;
                self.exiger(')')
            }
            _ => Err("nombre attendu".into()),
        }
    }
}
