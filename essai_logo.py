#!/usr/bin/env python3
"""Compilation prouvée : une source Logo secrète, son binaire, et les attaques d'une CI piratée.

Usage, sous Linux : python3 essai_logo.py [source.logo] [dessin.svg]
Sans argument : exemple/rosace.logo, dessinée dans rosace.svg. Environ 1 min, après la compilation.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

from commun import ICI, Controle, construire, empreinte, lancer, reussir


def compiler(dossier: Path, nom: str, source: str) -> tuple[Path, Path, str]:
    """Renvoie le binaire, la preuve et l'empreinte du compilateur."""
    fichier, binaire, preuve = (dossier / f"{nom}.{suite}" for suite in ("logo", "bin", "preuve"))
    fichier.write_text(source)
    lignes = reussir("compiler", fichier, binaire, preuve)
    print(f"    {lignes[0]}, binaire de {binaire.stat().st_size} octets")
    return binaire, preuve, lignes[1].split()[-1]


def main() -> int:
    chemin = Path(sys.argv[1]) if len(sys.argv) > 1 else ICI / "exemple/rosace.logo"
    dessin = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(f"{chemin.stem}.svg")
    source = chemin.read_text()
    construire()
    controle = Controle()
    with tempfile.TemporaryDirectory() as temporaire:
        dossier = Path(temporaire)
        binaire, preuve, programme = compiler(dossier, "honnete", source)
        approuvee = programme, empreinte(source)

        def dessiner(binaire: Path, preuve: Path, sortie: Path) -> subprocess.CompletedProcess:
            return lancer("dessiner", binaire, preuve, *approuvee, sortie)

        def attaquer(nom: str, raison: str, binaire: Path, preuve: Path) -> None:
            sortie = dossier / "pirate.svg"
            controle.decision(nom, f"REFUSÉ : {raison}", dessiner(binaire, preuve, sortie))
            if sortie.exists():
                controle.noter("le dessin du pirate a été exécuté", False)

        controle.decision("CI honnête", "ACCEPTÉ", dessiner(binaire, preuve, dessin))

        octets = bytearray(binaire.read_bytes())
        octets[len(octets) // 2] ^= 1
        abime = dossier / "abime.bin"
        abime.write_bytes(octets)
        attaquer("un seul bit changé dans le binaire", "ce n'est pas le binaire", abime, preuve)

        piege = source + "\nleve avance 20 baisse avance 60\n"
        binaire_piege, preuve_piege, _ = compiler(dossier, "piege", piege)
        attaquer("binaire échangé après le build", "ce n'est pas le binaire", binaire_piege, preuve)
        attaquer("trait ajouté à la source", "ce n'est pas la source", binaire_piege, preuve_piege)

        # Faire croire que le binaire piégé vient de la source approuvée.
        for attaque, nom in (("journal", "vraie preuve, affirmation modifiée"), ("factice", "preuve factice")):
            sortie = dossier / f"{attaque}.preuve"
            reussir("pirate", attaque, preuve_piege, programme, empreinte(piege), empreinte(source), sortie)
            attaquer(nom, "preuve invalide", binaire_piege, sortie)
    return controle.bilan()


if __name__ == "__main__":
    sys.exit(main())
