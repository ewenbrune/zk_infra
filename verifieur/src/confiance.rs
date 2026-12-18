//! Ce que la machine de déploiement croit, installé d'avance dans un fichier protégé :
//!
//! ```text
//! auditeur ssh-ed25519 AAAA...
//! compilateur <hash du compilateur prouvé>
//! projet rosace
//! version_minimum v0.0.1
//! ```

use std::{collections::BTreeMap, error::Error, fs};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Version([u32; 3]);

impl Version {
    /// Lit « v1.2.3 », et rien d'autre.
    pub fn lire(texte: &str) -> Result<Self, String> {
        let erreur = || format!("version incorrecte : {texte}");
        let nombres = texte.strip_prefix('v').ok_or_else(erreur)?.split('.').map(|n| {
            let canonique = n.bytes().all(|c| c.is_ascii_digit()) && (n == "0" || !n.starts_with('0'));
            canonique.then(|| n.parse().ok()).flatten()
        });
        let nombres: Vec<u32> = nombres.collect::<Option<_>>().ok_or_else(erreur)?;
        Ok(Version(nombres.try_into().map_err(|_| erreur())?))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "v{a}.{b}.{c}")
    }
}

pub struct Confiance {
    pub auditeur: String,
    pub compilateur: String,
    pub projet: String,
    pub version_minimum: Version,
}

impl Confiance {
    pub fn charger(chemin: &str) -> Result<Self, Box<dyn Error>> {
        let texte = fs::read_to_string(chemin)?;
        let mut valeurs: BTreeMap<&str, &str> = texte.lines().filter_map(|ligne| ligne.split_once(' ')).collect();
        let mut prendre = |nom: &str| valeurs.remove(nom).map(String::from).ok_or(format!("{nom} absent de {chemin}"));
        Ok(Confiance {
            auditeur: prendre("auditeur")?,
            compilateur: prendre("compilateur")?,
            projet: prendre("projet")?,
            version_minimum: Version::lire(&prendre("version_minimum")?)?,
        })
    }

    /// Enregistre en remplaçant le fichier d'un coup : une coupure ne le laisse pas à moitié écrit.
    pub fn enregistrer(&self, chemin: &str) -> Result<(), Box<dyn Error>> {
        let Confiance { auditeur, compilateur, projet, version_minimum } = self;
        let texte = format!(
            "auditeur {auditeur}\ncompilateur {compilateur}\nprojet {projet}\nversion_minimum {version_minimum}\n"
        );
        let provisoire = format!("{chemin}.nouveau");
        fs::write(&provisoire, texte)?;
        Ok(fs::rename(provisoire, chemin)?)
    }
}
