#!/usr/bin/env python3
"""La chaîne complète : source approuvée, tag signé, compilation prouvée, puis les attaques d'une CI piratée.

Usage, sous Linux : python3 essai_logo.py [source.logo] [dessin.svg]
Sans argument : exemple/rosace.logo, dessinée dans rosace.svg. Environ 1 min, après la compilation.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

from auditer import auditer
from commun import ICI, Controle, construire, lancer, empreinte, reussir

PROJET = "demo"


def executer(*commande: object) -> None:
    subprocess.run([str(c) for c in commande], check=True, stdout=subprocess.DEVNULL)


class Auditeur:
    """Une personne avec sa clé et son dépôt ; tout est jetable."""

    def __init__(self, dossier: Path) -> None:
        self.dossier, self.depot, self.cle = dossier, dossier / "depot", dossier / "cle"
        self.depot.mkdir(parents=True)
        executer("ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "", "-f", self.cle)
        executer("git", "init", "-q", "-b", "main", self.depot)
        for nom, valeur in (("user.name", "Essai"), ("user.email", "essai@example.com"), ("commit.gpgsign", "false")):
            executer("git", "-C", self.depot, "config", nom, valeur)

    def publique(self) -> str:
        return self.cle.with_suffix(".pub").read_text().strip()

    def signer(self, source: str, version: str, projet: str = PROJET) -> Path:
        """Enregistre la source, puis signe cette version."""
        (self.depot / "source.logo").write_text(source)
        executer("git", "-C", self.depot, "add", "source.logo")
        executer("git", "-C", self.depot, "commit", "-q", "--allow-empty", "-m", version)
        tag = self.dossier / f"{projet}-{version}.tag"
        auditer(str(self.depot), "source.logo", projet, version, str(self.cle), str(tag))
        return tag


def compiler(dossier: Path, nom: str, source: str, programme: str = "compiler") -> tuple[Path, Path]:
    """Renvoie le binaire et la preuve."""
    fichier, binaire, preuve = (dossier / f"{nom}.{suite}" for suite in ("logo", "bin", "preuve"))
    fichier.write_text(source)
    lignes = reussir(programme, fichier, binaire, preuve)
    print(f"    {lignes[0]}, binaire de {binaire.stat().st_size} octets")
    return binaire, preuve


def main() -> int:
    chemin = Path(sys.argv[1]) if len(sys.argv) > 1 else ICI / "exemple/rosace.logo"
    dessin = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(f"{chemin.stem}.svg")
    source = chemin.read_text()
    piege = source + "\nleve avance 20 baisse avance 60\n"
    construire()
    controle = Controle()
    with tempfile.TemporaryDirectory() as temporaire:
        dossier = Path(temporaire)
        auditeur, pirate = Auditeur(dossier / "auditeur"), Auditeur(dossier / "pirate")

        # Installé d'avance sur la machine de déploiement, sans rien demander à la CI.
        compilateur = reussir("empreinte")[0]
        confiance = dossier / "confiance.txt"
        confiance.write_text(
            f"auditeur {auditeur.publique()}\ncompilateur {compilateur}\nprojet {PROJET}\nversion_minimum v0.0.1\n"
        )

        binaire, preuve = compiler(dossier, "honnete", source)
        binaire_piege, preuve_piege = compiler(dossier, "piege", piege)

        def dessiner(binaire: Path, preuve: Path, tag: Path, sortie: Path) -> subprocess.CompletedProcess:
            return lancer("dessiner", binaire, preuve, tag, confiance, sortie)

        def attaquer(nom: str, raison: str, binaire: Path, preuve: Path, tag: Path) -> None:
            sortie, avant = dossier / "pirate.svg", confiance.read_text()
            controle.decision(nom, f"REFUSÉ : {raison}", dessiner(binaire, preuve, tag, sortie))
            if sortie.exists() or confiance.read_text() != avant:
                controle.noter("le refus a laissé des traces", False)

        tag = auditeur.signer(source, "v0.0.1")
        controle.decision("CI honnête", f"ACCEPTÉ : {PROJET} v0.0.1", dessiner(binaire, preuve, tag, dessin))

        print("\nAttaques sur le binaire et la preuve")
        octets = bytearray(binaire.read_bytes())
        octets[len(octets) // 2] ^= 1
        abime = dossier / "abime.bin"
        abime.write_bytes(octets)
        attaquer("un seul bit changé dans le binaire", "ce n'est pas le binaire", abime, preuve, tag)
        attaquer("binaire échangé après le build", "ce n'est pas le binaire", binaire_piege, preuve, tag)
        attaquer("trait ajouté à la source", "ce n'est pas la source", binaire_piege, preuve_piege, tag)
        # Faire croire que le binaire piégé vient de la source approuvée.
        for attaque, nom in (("journal", "vraie preuve, affirmation modifiée"), ("factice", "preuve factice")):
            sortie = dossier / f"{attaque}.preuve"
            reussir("pirate", attaque, preuve_piege, compilateur, empreinte(piege), empreinte(source), sortie)
            attaquer(nom, "preuve invalide", binaire_piege, sortie, tag)

        # Vraie source et vraie preuve, mais d'un autre compilateur.
        attaquer("compilateur remplacé", "preuve invalide", *compiler(dossier, "compilo", source, "compiler_piege"), tag)

        print("\nAttaques sur le tag")
        faux = pirate.signer(piege, "v0.0.2")
        attaquer("tag signé par le pirate", "le tag n'est pas signé par l'auditeur", binaire_piege, preuve_piege, faux)
        modifie = dossier / "modifie.tag"
        modifie.write_text(tag.read_text().replace(empreinte(source), empreinte(piege)))
        attaquer("hash remplacé dans le tag", "le tag n'est pas signé par l'auditeur", binaire_piege, preuve_piege, modifie)
        nu = dossier / "nu.tag"
        nu.write_text(tag.read_text().split("-----BEGIN")[0])
        attaquer("tag sans signature", "tag non signé", binaire, preuve, nu)
        autre = auditeur.signer(piege, "v0.0.3", projet="autre")
        attaquer("tag d'un autre projet du même auditeur", "tag d'un autre projet", binaire_piege, preuve_piege, autre)

        print("\nMise à jour")
        nouveau = auditeur.signer(source, "v0.0.10")
        controle.decision("nouvelle version", f"ACCEPTÉ : {PROJET} v0.0.10", dessiner(binaire, preuve, nouveau, dessin))
        attaquer("retour à une ancienne version", "version v0.0.1 trop ancienne", binaire, preuve, tag)
    return controle.bilan()


if __name__ == "__main__":
    sys.exit(main())
