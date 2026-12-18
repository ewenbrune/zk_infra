#!/usr/bin/env python3
"""Côté auditeur, sur sa propre machine : approuve une version en signant un tag Git.

Usage : python3 auditer.py <dépôt> <fichier> <projet> <version> <clé SSH privée> <sortie.tag>
Exemple : python3 auditer.py . rosace.logo rosace v0.0.1 ~/.ssh/id_ed25519 rosace.tag

Le tag signé est public : il ne contient que le hash de la source. À lancer après avoir relu le
fichier tel qu'il est dans le dernier commit ; la clé privée ne doit jamais aller sur la CI.
"""

import hashlib
import subprocess
import sys
from pathlib import Path


def git(depot: str, *arguments: str, entree: bytes | None = None) -> bytes:
    return subprocess.run(["git", "-C", depot, *arguments], input=entree, stdout=subprocess.PIPE, check=True).stdout


def auditer(depot: str, fichier: str, projet: str, version: str, cle: str, sortie: str) -> None:
    commit = git(depot, "rev-parse", "HEAD").decode().strip()
    source = git(depot, "show", f"{commit}:{fichier}")
    message = f"projet {projet}\nsource {hashlib.sha256(source).hexdigest()}\n"
    reglages = "-c", "gpg.format=ssh", "-c", f"user.signingkey={Path(cle).expanduser().resolve()}"
    git(depot, *reglages, "tag", "-s", "--cleanup=verbatim", "-F", "-", version, commit, entree=message.encode())
    Path(sortie).write_bytes(git(depot, "cat-file", "tag", version))


if __name__ == "__main__":
    if len(sys.argv) != 7:
        sys.exit(__doc__)
    auditer(*sys.argv[1:])
