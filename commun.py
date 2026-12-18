"""Outils communs aux essais : compiler le projet, lancer ses programmes, contrôler les décisions."""

import hashlib
import os
import subprocess
from pathlib import Path

ICI = Path(__file__).resolve().parent
CIBLE = Path.home() / ".cache" / "preuve-tests"
ENV = os.environ | {
    "CARGO_TARGET_DIR": str(CIBLE),
    "PATH": f"{Path.home()}/.cargo/bin:{Path.home()}/.risc0/bin:{os.environ['PATH']}",
    "RISC0_DEV_MODE": "0",
}


def construire() -> None:
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ICI, env=ENV, check=True)


def lancer(programme: str, *arguments: object, **variables: str) -> subprocess.CompletedProcess:
    commande = [str(CIBLE / "release" / programme), *map(str, arguments)]
    return subprocess.run(commande, env=ENV | variables, capture_output=True, text=True)


def reussir(programme: str, *arguments: object) -> list[str]:
    """Lance un programme qui doit réussir ; renvoie les lignes affichées."""
    resultat = lancer(programme, *arguments)
    if resultat.returncode:
        raise RuntimeError(resultat.stderr.strip().splitlines()[-1])
    return resultat.stdout.splitlines()


def empreinte(contenu: str | bytes) -> str:
    return hashlib.sha256(contenu.encode() if isinstance(contenu, str) else contenu).hexdigest()


class Controle:
    """Compte les décisions inattendues."""

    def __init__(self) -> None:
        self.erreurs = 0

    def noter(self, nom: str, correct: bool, message: str = "") -> None:
        self.erreurs += not correct
        print(f"{'ok    ' if correct else 'ERREUR'} {nom}" + (f"\n    {message}" if message else ""), flush=True)

    def decision(self, nom: str, attendu: str, resultat: subprocess.CompletedProcess) -> None:
        """Vérifie la décision et sa raison : un refus pour une autre raison ne prouverait rien."""
        accepte = attendu.startswith("ACCEPTÉ")
        correct = resultat.stdout.startswith(attendu) and (resultat.returncode == 0) == accepte
        self.noter(nom, correct, (resultat.stdout or resultat.stderr).strip().splitlines()[0])

    def bilan(self) -> int:
        print(f"{self.erreurs} erreur(s)." if self.erreurs else "Tout est conforme.")
        return bool(self.erreurs)
