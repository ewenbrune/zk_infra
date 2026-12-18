#!/usr/bin/env python3
"""Essai de bout en bout : une preuve honnête, puis les attaques d'une CI piratée.

Usage, sous Linux : python3 essai.py (environ 1 min 30, après la compilation)
"""

import hashlib
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ICI = Path(__file__).resolve().parent
CIBLE = Path.home() / ".cache" / "preuve-tests"
ENV = os.environ | {
    "CARGO_TARGET_DIR": str(CIBLE),
    "PATH": f"{Path.home()}/.cargo/bin:{Path.home()}/.risc0/bin:{os.environ['PATH']}",
    "RISC0_DEV_MODE": "0",
}
CODE = (ICI / "exemple/prix.code").read_text()
TESTS = (ICI / "exemple/prix.tests").read_text()


def lancer(programme: str, *arguments: object, **variables: str) -> subprocess.CompletedProcess:
    commande = [str(CIBLE / "release" / programme), *map(str, arguments)]
    return subprocess.run(commande, env=ENV | variables, capture_output=True, text=True)


def empreinte(texte: str) -> str:
    return hashlib.sha256(texte.encode()).hexdigest()


def prouver(dossier: Path, nom: str, code: str, tests: str) -> tuple[Path, str]:
    """Renvoie la preuve et l'empreinte du programme ; échoue si aucune preuve n'est produite."""
    fichiers = dossier / f"{nom}.code", dossier / f"{nom}.tests"
    for fichier, texte in zip(fichiers, (code, tests)):
        fichier.write_text(texte)
    preuve = dossier / f"{nom}.preuve"
    resultat = lancer("prouveur", *fichiers, preuve)
    if resultat.returncode:
        raise RuntimeError(resultat.stderr.strip().splitlines()[-1])
    lignes = resultat.stdout.splitlines()
    print(f"    {lignes[0]}")
    return preuve, lignes[1].split()[-1]


def main() -> int:
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ICI, env=ENV, check=True)
    erreurs = 0

    def controler(nom: str, attendu: str, resultat: subprocess.CompletedProcess) -> None:
        """Vérifie la décision et sa raison : un refus pour une autre raison ne prouverait rien."""
        nonlocal erreurs
        accepte = attendu.startswith("ACCEPTÉ")
        correct = resultat.stdout.startswith(attendu) and (resultat.returncode == 0) == accepte
        erreurs += not correct
        message = (resultat.stdout or resultat.stderr).strip().splitlines()[0]
        print(f"{'ok    ' if correct else 'ERREUR'} {nom}\n    {message}", flush=True)

    with tempfile.TemporaryDirectory() as temporaire:
        dossier = Path(temporaire)
        honnete, programme = prouver(dossier, "honnete", CODE, TESTS)
        approuve = programme, empreinte(CODE), empreinte(TESTS)
        controler("CI honnête", "ACCEPTÉ : 3 tests", lancer("verifieur", honnete, *approuve))

        try:
            prouver(dossier, "faux", CODE.replace("20", "10"), TESTS)
            erreurs += 1
            print("ERREUR une preuve a été produite alors que les tests échouent")
        except RuntimeError as erreur:
            print(f"ok     tests ratés : aucune preuve possible\n    {erreur}")

        piege = CODE + "fn porte_derobee(x) = x\n"
        preuve, _ = prouver(dossier, "piege", piege, TESTS)
        controler("code piégé, tests réussis", "REFUSÉ : ce n'est pas le code", lancer("verifieur", preuve, *approuve))

        preuve, _ = prouver(dossier, "vide", CODE, "1 == 1\n")
        controler("tests remplacés par 1 == 1", "REFUSÉ : ce ne sont pas les tests", lancer("verifieur", preuve, *approuve))

        # Le pirate vise ici le déploiement de son code : le vérifieur l'attend donc.
        vise = programme, empreinte(piege), empreinte(TESTS)
        for attaque, nom in (("journal", "vraie preuve, affirmation modifiée"), ("factice", "preuve factice du mode développement")):
            sortie = dossier / f"{attaque}.preuve"
            fabrication = lancer("pirate", attaque, honnete, empreinte(piege), sortie)
            if fabrication.returncode:
                raise RuntimeError(fabrication.stderr)
            controler(nom, "REFUSÉ : preuve invalide", lancer("verifieur", sortie, *vise))

        # La bibliothèque arrête alors le vérifieur : pas de décision, donc pas de déploiement.
        resultat = lancer("verifieur", dossier / "factice.preuve", *vise, RISC0_DEV_MODE="1")
        sur = resultat.returncode != 0 and "ACCEPTÉ" not in resultat.stdout
        erreurs += not sur
        print(f"{'ok    ' if sur else 'ERREUR'} preuve factice, mode développement activé de force")

        octets = bytearray(honnete.read_bytes())
        octets[len(octets) // 2] ^= 1
        (dossier / "abimee.preuve").write_bytes(octets)
        controler("un seul bit changé", "REFUSÉ : preuve invalide", lancer("verifieur", dossier / "abimee.preuve", *approuve))

        autre = "0" * 64, *approuve[1:]
        controler("preuve d'un autre programme", "REFUSÉ : preuve invalide", lancer("verifieur", honnete, *autre))

    print("Tout est conforme." if not erreurs else f"{erreurs} erreur(s).")
    return bool(erreurs)


if __name__ == "__main__":
    sys.exit(main())
