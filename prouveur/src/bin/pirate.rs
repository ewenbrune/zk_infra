//! Attaques pour l'essai : fait dire autre chose à une preuve, en remplaçant un hash par un autre.
//! Usage : pirate journal|factice <entrée.preuve> <programme> <hash à remplacer> <nouveau hash> <sortie.preuve>

use risc0_zkvm::{sha::Digest, FakeReceipt, InnerReceipt, Receipt, ReceiptClaim};
use std::{env, error::Error, fs};

fn lire_hash(texte: &str) -> Result<[u8; 32], Box<dyn Error>> {
    Ok(hex::decode(texte)?.try_into().map_err(|_| "hash invalide")?)
}

/// Dans ce qui est rendu public, chaque octet d'un hash occupe un mot de 4 octets.
fn en_mots(hash: [u8; 32]) -> Vec<u8> {
    hash.iter().flat_map(|octet| u32::from(*octet).to_le_bytes()).collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [attaque, entree, programme, ancien, nouveau, sortie] = &arguments[..] else {
        return Err("usage : pirate journal|factice <entrée> <programme> <ancien hash> <nouveau hash> <sortie>".into());
    };
    let vraie: Receipt = bincode::deserialize(&fs::read(entree)?)?;
    let mut public = vraie.journal.bytes.clone();
    let (ancien, nouveau) = (en_mots(lire_hash(ancien)?), en_mots(lire_hash(nouveau)?));
    let position = public.windows(ancien.len()).position(|mots| mots == ancien).ok_or("hash absent de la preuve")?;
    public[position..position + nouveau.len()].copy_from_slice(&nouveau);

    let sceau = match attaque.as_str() {
        // Garder la vraie preuve, mais changer ce qu'elle affirme.
        "journal" => vraie.inner,
        // Preuve vide du mode développement : elle affirme tout, sans rien prouver.
        "factice" => {
            let programme = Digest::from(lire_hash(programme)?);
            InnerReceipt::Fake(FakeReceipt::new(ReceiptClaim::ok(programme, public.clone())))
        }
        _ => return Err("attaque inconnue".into()),
    };
    fs::write(sortie, bincode::serialize(&Receipt::new(sceau, public))?)?;
    Ok(())
}
