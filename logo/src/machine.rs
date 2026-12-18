//! La machine à tortue : exécute un binaire et renvoie les traits dessinés.
//! Elle ne fait confiance à aucun binaire : adresses, pile et durée sont contrôlées.

use crate::{op, ENTETE};

const ETAPES_MAX: u32 = 5_000_000;
const PILE_MAX: usize = 10_000;
const APPELS_MAX: usize = 1_000;
const TRAITS_MAX: usize = 100_000;

/// Un trait, de (x, y) à (x, y) ; y augmente vers le haut.
pub type Segment = ((f64, f64), (f64, f64));

struct Machine<'a> {
    binaire: &'a [u8],
    position: usize,
    pile: Vec<i32>,
    /// Appels en cours : adresse de retour et début des paramètres de l'appelant.
    appels: Vec<(usize, usize)>,
    base: usize,
}

impl Machine<'_> {
    fn octets<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let octets = self.binaire.get(self.position..self.position + N).ok_or("binaire tronqué")?;
        self.position += N;
        Ok(octets.try_into().unwrap())
    }

    fn adresse(&mut self) -> Result<usize, String> {
        Ok(u32::from_le_bytes(self.octets()?) as usize)
    }

    fn depiler(&mut self) -> Result<i32, String> {
        self.pile.pop().ok_or("pile vide".into())
    }

    fn empiler(&mut self, valeur: i32) -> Result<(), String> {
        if self.pile.len() == PILE_MAX {
            return Err("pile pleine".into());
        }
        self.pile.push(valeur);
        Ok(())
    }
}

pub fn executer(binaire: &[u8]) -> Result<Vec<Segment>, String> {
    if !binaire.starts_with(ENTETE) {
        return Err("ce n'est pas un binaire de tortue".into());
    }
    let mut m = Machine { binaire, position: ENTETE.len(), pile: Vec::new(), appels: Vec::new(), base: 0 };
    let (mut x, mut y, mut cap, mut baisse) = (0.0, 0.0, 0_i32, true);
    let mut traits = Vec::new();
    for _ in 0..ETAPES_MAX {
        let [operation] = m.octets()?;
        match operation {
            op::FIN => return Ok(traits),
            op::POUSSE => {
                let valeur = i32::from_le_bytes(m.octets()?);
                m.empiler(valeur)?;
            }
            op::CHARGE => {
                let [numero] = m.octets()?;
                let valeur = *m.pile.get(m.base + numero as usize).ok_or("paramètre absent")?;
                m.empiler(valeur)?;
            }
            op::PLUS | op::MOINS | op::FOIS | op::DIVISE | op::INFERIEUR | op::SUPERIEUR | op::EGAL => {
                let (droite, gauche) = (m.depiler()?, m.depiler()?);
                let resultat = match operation {
                    op::PLUS => gauche.checked_add(droite),
                    op::MOINS => gauche.checked_sub(droite),
                    op::FOIS => gauche.checked_mul(droite),
                    op::DIVISE => gauche.checked_div(droite),
                    op::INFERIEUR => Some((gauche < droite) as i32),
                    op::SUPERIEUR => Some((gauche > droite) as i32),
                    _ => Some((gauche == droite) as i32),
                };
                m.empiler(resultat.ok_or("nombre trop grand ou division par zéro")?)?;
            }
            op::AVANCE => {
                let (sinus, cosinus) = f64::from(cap).to_radians().sin_cos();
                let distance = f64::from(m.depiler()?);
                let arrivee = (x + distance * sinus, y + distance * cosinus);
                if baisse && distance != 0.0 {
                    if traits.len() == TRAITS_MAX {
                        return Err("trop de traits".into());
                    }
                    traits.push(((x, y), arrivee));
                }
                (x, y) = arrivee;
            }
            op::DROITE => cap = (cap + m.depiler()? % 360).rem_euclid(360),
            op::LEVE => baisse = false,
            op::BAISSE => baisse = true,
            op::SAUT => m.position = m.adresse()?,
            op::SAUT_SI_FAUX => {
                let adresse = m.adresse()?;
                if m.depiler()? == 0 {
                    m.position = adresse;
                }
            }
            op::BOUCLE => {
                let sortie = m.adresse()?;
                let reste = m.depiler()?;
                if reste > 0 {
                    m.empiler(reste - 1)?;
                } else {
                    m.position = sortie;
                }
            }
            op::APPEL => {
                let adresse = m.adresse()?;
                let [parametres] = m.octets()?;
                if m.appels.len() == APPELS_MAX {
                    return Err("trop d'appels imbriqués".into());
                }
                let base = m.pile.len().checked_sub(parametres as usize).ok_or("paramètre absent")?;
                m.appels.push((m.position, m.base));
                (m.position, m.base) = (adresse, base);
            }
            op::RETOUR => {
                m.pile.truncate(m.base);
                (m.position, m.base) = m.appels.pop().ok_or("retour sans appel")?;
            }
            inconnue => return Err(format!("instruction inconnue : {inconnue}")),
        }
    }
    Err("programme trop long".into())
}

/// Dessin au format SVG, cadré sur les traits.
pub fn svg(traits: &[Segment]) -> String {
    const MARGE: f64 = 10.0;
    let points = || traits.iter().flat_map(|(a, b)| [a, b]);
    let bornes = |valeur: fn(&(f64, f64)) -> f64| {
        points().map(valeur).fold((0.0_f64, 0.0_f64), |(min, max), v| (min.min(v), max.max(v)))
    };
    let ((gauche, droite), (bas, haut)) = (bornes(|p| p.0), bornes(|p| p.1));
    let chemin: String =
        traits.iter().map(|((x1, y1), (x2, y2))| format!("M{x1:.2} {:.2}L{x2:.2} {:.2}", -y1, -y2)).collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.2} {:.2} {:.2} {:.2}\">\
         <path d=\"{chemin}\" fill=\"none\" stroke=\"#567\" stroke-width=\"1.5\" stroke-linecap=\"round\"/></svg>\n",
        gauche - MARGE,
        -haut - MARGE,
        droite - gauche + 2.0 * MARGE,
        haut - bas + 2.0 * MARGE,
    )
}
