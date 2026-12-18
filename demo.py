#!/usr/bin/env python3
"""Démonstration à montrer en direct : le chemin normal, puis une attaque à la fois.

Usage, sous Linux : python3 demo.py [--sans-pause]
Entrée passe à la scène suivante. Le dessin accepté est écrit dans demo.svg.
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from commun import ICI, Controle, construire, empreinte, lancer, reussir
from essai_logo import PROJET, Auditeur

PAUSE = "--sans-pause" not in sys.argv
GRAS, VERT, ROUGE, GRIS, FIN = ("\033[1m", "\033[32m", "\033[31m", "\033[90m", "\033[0m") if sys.stdout.isatty() else [""] * 5


def scene(titre: str, *explications: str) -> None:
    if PAUSE:
        input(f"\n{GRIS}Entrée pour continuer{FIN}")
    print(f"\n{GRAS}=== {titre} ==={FIN}")
    for explication in explications:
        print(explication)
    print(flush=True)


def montrer(*commande: object) -> None:
    """Affiche la commande, sans les dossiers provisoires."""
    print(f"{GRIS}$ {' '.join(Path(str(mot)).name for mot in commande)}{FIN}", flush=True)


def main() -> int:
    construire()
    controle = Controle()
    source = (ICI / "exemple/rosace.logo").read_text()
    piege = source + "\nleve avance 20 baisse avance 60\n"
    with tempfile.TemporaryDirectory() as temporaire:
        dossier = Path(temporaire)
        auditeur, pirate = Auditeur(dossier / "auditeur"), Auditeur(dossier / "pirate")
        confiance = dossier / "confiance.txt"

        def compiler(nom: str, texte: str, programme: str = "compiler") -> tuple[Path, Path]:
            fichier, binaire, preuve = (dossier / f"{nom}.{suite}" for suite in ("logo", "bin", "preuve"))
            fichier.write_text(texte)
            montrer(programme, fichier, binaire, preuve)
            print("\n".join(reussir(programme, fichier, binaire, preuve)))
            return binaire, preuve

        def deployer(attendu: str, binaire: Path, preuve: Path, tag: Path) -> None:
            dessin = dossier / "dessin.svg"
            dessin.unlink(missing_ok=True)
            montrer("dessiner", binaire, preuve, tag, confiance, dessin)
            resultat = lancer("dessiner", binaire, preuve, tag, confiance, dessin)
            accepte = attendu.startswith("ACCEPTÉ")
            print(f"{GRAS}{VERT if accepte else ROUGE}{(resultat.stdout or resultat.stderr).strip()}{FIN}")
            if not resultat.stdout.startswith(attendu) or dessin.exists() != accepte:
                controle.noter(f"attendu : {attendu}", False)
            elif accepte:
                shutil.copy(dessin, "demo.svg")
            else:
                print("Aucun dessin : le binaire n'a pas tourné.")

        def signer(qui: Auditeur, texte: str, version: str, projet: str = PROJET) -> Path:
            montrer("python3", "auditer.py", "depot", "source.logo", projet, version, qui.cle, f"{projet}-{version}.tag")
            return qui.signer(texte, version, projet)

        scene("1. L'auditeur approuve", "Il relit la source secrète, puis signe son hash avec sa clé privée.")
        print(source)
        tag = signer(auditeur, source, "v0.0.1")
        print(tag.read_text())

        scene("2. On prépare la machine de déploiement",
              "L'auditeur a relu et construit le compilateur : il en relève l'empreinte, sans passer par la CI.",
              "Voici tout ce que la machine croira :")
        montrer("empreinte")
        compilateur = reussir("empreinte")[0]
        print(f"{compilateur}\n")
        confiance.write_text(
            f"auditeur {auditeur.publique()}\ncompilateur {compilateur}\nprojet {PROJET}\nversion_minimum v0.0.1\n"
        )
        print(confiance.read_text())

        scene("3. La CI compile et prouve", "Le compilateur tourne dans la zkVM : il sort un binaire et une preuve.")
        binaire, preuve = compiler("rosace", source)
        print(f"{binaire.stat().st_size} octets de binaire, {preuve.stat().st_size // 1000} ko de preuve")

        scene("4. Le déploiement contrôle", "Il n'a pas la source : seulement le tag, la preuve et le binaire.")
        deployer(f"ACCEPTÉ : {PROJET} v0.0.1", binaire, preuve, tag)

        scene("Attaque 1 : un bit changé dans le binaire", "Contrôle visé : le hash du fichier reçu.")
        octets = bytearray(binaire.read_bytes())
        octets[len(octets) // 2] ^= 1
        abime = dossier / "abime.bin"
        abime.write_bytes(octets)
        deployer("REFUSÉ : ce n'est pas le binaire prouvé", abime, preuve, tag)

        scene("Attaque 2 : la source est piégée avant la compilation",
              "La preuve est vraie, mais pour une autre source. Contrôle visé : S de la preuve = S du tag.")
        binaire_piege, preuve_piege = compiler("piege", piege)
        deployer("REFUSÉ : ce n'est pas la source approuvée", binaire_piege, preuve_piege, tag)

        scene("Attaque 3 : le binaire est échangé après la compilation",
              "Vraie preuve, vrai tag, mais binaire piégé. Contrôle visé : le hash du fichier reçu.")
        deployer("REFUSÉ : ce n'est pas le binaire prouvé", binaire_piege, preuve, tag)

        for numero, attaque, titre, explication in (
            (4, "journal", "on réécrit ce qu'affirme la preuve", "Le pirate remplace S piégé par S approuvé dans la preuve."),
            (5, "factice", "une preuve vide", "Une preuve du mode développement, qui affirme tout sans rien prouver."),
        ):
            scene(f"Attaque {numero} : {titre}", f"{explication} Contrôle visé : les maths de la preuve.")
            fausse = dossier / f"{attaque}.preuve"
            montrer("pirate", attaque, preuve_piege, "...", fausse)
            reussir("pirate", attaque, preuve_piege, compilateur, empreinte(piege), empreinte(source), fausse)
            deployer("REFUSÉ : preuve invalide", binaire_piege, fausse, tag)

        scene("Attaque 6 : le pirate signe lui-même", "Contrôle visé : la signature de l'auditeur.")
        deployer("REFUSÉ : le tag n'est pas signé par l'auditeur", binaire_piege, preuve_piege, signer(pirate, piege, "v0.0.2"))

        scene("Attaque 7 : on change le hash dans le vrai tag", "Contrôle visé : la signature de l'auditeur.")
        modifie = dossier / "modifie.tag"
        modifie.write_text(tag.read_text().replace(empreinte(source), empreinte(piege)))
        deployer("REFUSÉ : le tag n'est pas signé par l'auditeur", binaire_piege, preuve_piege, modifie)

        scene("Attaque 8 : on retire la signature", "Contrôle visé : la présence d'une signature.")
        nu = dossier / "nu.tag"
        nu.write_text(tag.read_text().split("-----BEGIN")[0])
        deployer("REFUSÉ : tag non signé", binaire, preuve, nu)

        scene("Attaque 9 : le tag d'un autre projet", "L'auditeur l'a vraiment signé, mais pas pour cette machine.")
        autre = signer(auditeur, piege, "v0.0.3", "autre")
        deployer("REFUSÉ : tag d'un autre projet", binaire_piege, preuve_piege, autre)

        scene("Mise à jour : l'auditeur signe la v0.0.10", "Le chemin normal, une deuxième fois.")
        nouveau = signer(auditeur, source, "v0.0.10")
        deployer(f"ACCEPTÉ : {PROJET} v0.0.10", binaire, preuve, nouveau)
        print(confiance.read_text().splitlines()[-1])

        scene("Attaque 10 : retour à l'ancienne version", "Vrai tag, vraie preuve, mais version dépassée.")
        deployer("REFUSÉ : version v0.0.1 trop ancienne", binaire, preuve, tag)

        scene("Attaque 11 : le pirate remplace le compilateur",
              "Le sien annonce la bonne source, mais ajoute un trait au binaire. Sa preuve est vraie, pour ce compilateur-là.",
              "Contrôle visé : l'empreinte du compilateur.")
        deployer("REFUSÉ : preuve invalide", *compiler("rosace", source, "compiler_piege"), nouveau)
    print()
    return controle.bilan()


if __name__ == "__main__":
    sys.exit(main())
