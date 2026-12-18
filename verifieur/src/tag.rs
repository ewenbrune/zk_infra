//! Lit un tag Git signé avec une clé SSH, tel que l'affiche `git cat-file tag`.

use crate::confiance::Version;
use ssh_key::{PublicKey, SshSig};

const DEBUT_SIGNATURE: &str = "-----BEGIN SSH SIGNATURE-----";

/// Ce que l'auditeur approuve.
#[derive(Debug, PartialEq)]
pub struct Approbation {
    pub version: Version,
    pub projet: String,
    /// Hash de la source, en hexadécimal.
    pub source: String,
}

/// Renvoie l'approbation, seulement si l'auditeur l'a signée.
pub fn ouvrir(tag: &str, auditeur: &str) -> Result<Approbation, String> {
    let position = tag.find(DEBUT_SIGNATURE).ok_or("tag non signé")?;
    let (contenu, signature) = tag.split_at(position);
    let auditeur = PublicKey::from_openssh(auditeur).map_err(|e| format!("clé de l'auditeur illisible ({e})"))?;
    let signature = SshSig::from_pem(signature).map_err(|e| format!("signature illisible ({e})"))?;
    // « git » est l'usage déclaré par Git : une signature faite pour autre chose ne convient pas.
    auditeur
        .verify("git", contenu.as_bytes(), &signature)
        .map_err(|_| "le tag n'est pas signé par l'auditeur")?;
    lire(contenu)
}

/// Format strict : toute ligne absente, en trop ou déplacée est refusée.
fn lire(contenu: &str) -> Result<Approbation, String> {
    let lignes: Vec<&str> = contenu.split('\n').collect();
    let [objet, "type commit", nom, auteur, "", projet, source, ""] = lignes[..] else {
        return Err("tag mal formé".into());
    };
    let valeur = |ligne: &str, champ: &str| {
        let valeur = ligne.strip_prefix(champ).and_then(|reste| reste.strip_prefix(' '));
        valeur.map(String::from).ok_or(format!("tag mal formé : {champ} attendu"))
    };
    valeur(objet, "object")?;
    valeur(auteur, "tagger")?;
    Ok(Approbation {
        version: Version::lire(&valeur(nom, "tag")?)?,
        projet: valeur(projet, "projet")?,
        source: valeur(source, "source")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTENU: &str = "object 12ab\ntype commit\ntag v0.10.2\ntagger A <a@b.c> 1 +0000\n\nprojet rosace\nsource 34cd\n";

    #[test]
    fn lit_un_tag() {
        let attendu = Approbation {
            version: Version::lire("v0.10.2").unwrap(),
            projet: "rosace".into(),
            source: "34cd".into(),
        };
        assert_eq!(lire(CONTENU), Ok(attendu));
    }

    #[test]
    fn refuse_un_tag_mal_forme() {
        for (avant, apres) in [
            ("source 34cd\n", ""),
            ("source 34cd\n", "source 34cd\nsource 56ef\n"),
            ("projet rosace\nsource 34cd", "source 34cd\nprojet rosace"),
            ("type commit", "type tree"),
            ("tag v0.10.2", "tag main"),
            ("source", "Source"),
        ] {
            assert!(lire(&CONTENU.replace(avant, apres)).is_err(), "{apres}");
        }
    }

    #[test]
    fn refuse_un_tag_sans_signature() {
        assert_eq!(ouvrir(CONTENU, "ssh-ed25519 AAAA"), Err("tag non signé".into()));
    }

    #[test]
    fn compare_les_versions_comme_des_nombres() {
        let version = |texte| Version::lire(texte).unwrap();
        assert!(version("v0.0.2") < version("v0.0.10"));
        assert!(version("v0.9.9") < version("v1.0.0"));
        for texte in ["0.0.1", "v1.0", "v1.0.0.0", "v1.0.x", "v01.0.0", "v1..0", "v+1.0.0", "main", "v1.0.99999999999"] {
            assert!(Version::lire(texte).is_err(), "{texte}");
        }
    }
}
