#!/usr/bin/env python3
"""Tests prouvés : une preuve honnête, puis les attaques d'une CI piratée.

Usage, sous Linux : python3 essai.py (environ 1 min, après la compilation)
"""

import sys
import tempfile
from pathlib import Path

from commun import ICI, Controle, construire, empreinte, lancer, reussir

CODE = (ICI / "exemple/prix.code").read_text()
TESTS = (ICI / "exemple/prix.tests").read_text()


def prouver(dossier: Path, nom: str, code: str, tests: str) -> tuple[Path, str]:
    """Renvoie la preuve et l'empreinte du programme ; échoue si aucune preuve n'est produite."""
    fichiers = dossier / f"{nom}.code", dossier / f"{nom}.tests"
    for fichier, texte in zip(fichiers, (code, tests)):
        fichier.write_text(texte)
    preuve = dossier / f"{nom}.preuve"
    lignes = reussir("prouveur", *fichiers, preuve)
    print(f"    {lignes[0]}")
    return preuve, lignes[1].split()[-1]


def main() -> int:
    construire()
    controle = Controle()
    with tempfile.TemporaryDirectory() as temporaire:
        dossier = Path(temporaire)
        honnete, programme = prouver(dossier, "honnete", CODE, TESTS)
        approuve = programme, empreinte(CODE), empreinte(TESTS)
        controle.decision("CI honnête", "ACCEPTÉ : 3 tests", lancer("verifieur", honnete, *approuve))

        try:
            prouver(dossier, "faux", CODE.replace("20", "10"), TESTS)
            controle.noter("une preuve a été produite alors que les tests échouent", False)
        except RuntimeError as erreur:
            controle.noter("tests ratés : aucune preuve possible", "tests ratés" in str(erreur), str(erreur))

        piege = CODE + "fn porte_derobee(x) = x\n"
        preuve, _ = prouver(dossier, "piege", piege, TESTS)
        controle.decision("code piégé, tests réussis", "REFUSÉ : ce n'est pas le code", lancer("verifieur", preuve, *approuve))

        preuve, _ = prouver(dossier, "vide", CODE, "1 == 1\n")
        controle.decision(
            "tests remplacés par 1 == 1", "REFUSÉ : ce ne sont pas les tests", lancer("verifieur", preuve, *approuve)
        )

        # Le pirate vise ici le déploiement de son code : le vérifieur l'attend donc.
        vise = programme, empreinte(piege), empreinte(TESTS)
        for attaque, nom in (("journal", "vraie preuve, affirmation modifiée"), ("factice", "preuve factice")):
            sortie = dossier / f"{attaque}.preuve"
            reussir("pirate", attaque, honnete, programme, empreinte(CODE), empreinte(piege), sortie)
            controle.decision(nom, "REFUSÉ : preuve invalide", lancer("verifieur", sortie, *vise))

        # La bibliothèque arrête alors le vérifieur : pas de décision, donc pas de déploiement.
        resultat = lancer("verifieur", dossier / "factice.preuve", *vise, RISC0_DEV_MODE="1")
        sur = resultat.returncode != 0 and "ACCEPTÉ" not in resultat.stdout
        controle.noter("preuve factice, mode développement activé de force", sur)

        octets = bytearray(honnete.read_bytes())
        octets[len(octets) // 2] ^= 1
        abimee = dossier / "abimee.preuve"
        abimee.write_bytes(octets)
        controle.decision("un seul bit changé", "REFUSÉ : preuve invalide", lancer("verifieur", abimee, *approuve))

        autre = "0" * 64, *approuve[1:]
        controle.decision("preuve d'un autre programme", "REFUSÉ : preuve invalide", lancer("verifieur", honnete, *autre))
    return controle.bilan()


if __name__ == "__main__":
    sys.exit(main())
