# Preuves ZK pour une CI

Prouver d'où vient un binaire, sans le recompiler : la CI fabrique la preuve une fois, et n'importe quelle machine la
vérifie en quelques millisecondes. Utile pour un système embarqué, un réseau isolé ou un grand parc de machines.

Deux démonstrations avec la zkVM RISC Zero 3.2.0 :

1. **Compilation prouvée** : « ce binaire vient bien de la source approuvée », avec un tag Git signé.
2. **Tests prouvés** : « ces tests approuvés passent sur ce code approuvé ».

## 1. Compilation prouvée, en mini-Logo

    auditeur :    relit source.logo, signe un tag           --> tag
    CI :          compile source.logo dans la zkVM          --> binaire + preuve
    déploiement : tag + binaire + preuve                    --> la tortue dessine, ou refus

Le déploiement n'a besoin ni de la source, ni du compilateur. La source peut donc aussi rester secrète.

Le vérifieur contrôle trois maillons, dans l'ordre :

| Maillon | Garanti par |
|---|---|
| Cette version de la source est approuvée | la signature du tag |
| Cette source, compilée, donne ce binaire | la preuve ZK |
| Le fichier reçu est ce binaire | son hash |

Il refuse aussi le tag d'un autre projet, et tout retour à une version antérieure.

| `exemple/rosace.logo` | `exemple/arbre.logo` |
|---|---|
| <img src="exemple/rosace.svg" width="300"> | <img src="exemple/arbre.svg" width="300"> |

| Instruction | Effet |
|---|---|
| `avance 100`, `recule 100` | Déplace la tortue (`av`, `re`) |
| `droite 90`, `gauche 90` | Tourne, en degrés (`dr`, `ga`) |
| `leve`, `baisse` | Lève ou baisse le crayon (`lc`, `bc`) |
| `repete 4 [ ... ]` | Répète |
| `si :n > 0 [ ... ]` | Condition : `<`, `>` ou `=` |
| `pour carre :cote ... fin` | Définit une procédure, appelée par `carre 100` |

Les nombres sont entiers, avec `+ - * /` et des parenthèses. Un commentaire commence par `#`.

## 2. Tests prouvés

Un code et ses tests, dans un langage de fonctions sur des entiers : voir `exemple/prix.code` et `exemple/prix.tests`.

## Lancer

Sous Linux, avec Rust et RISC Zero installés. Chaque essai joue aussi les attaques d'une CI piratée (environ 1 min) :

    python3 demo.py                                  # pas à pas, à montrer en direct
    python3 essai_logo.py                            # dessine rosace.svg
    python3 essai_logo.py exemple/arbre.logo arbre.svg
    python3 essai.py

À la main, les programmes sont dans `~/.cache/preuve-tests/release` :

    empreinte                                                                            # l'auditeur, une fois
    python3 auditer.py <dépôt> source.logo rosace v0.0.1 ~/.ssh/id_ed25519 rosace.tag    # l'auditeur
    compiler source.logo dessin.bin dessin.preuve                                        # la CI
    dessiner dessin.bin dessin.preuve rosace.tag confiance.txt dessin.svg                # le déploiement
    prouveur prix.code prix.tests prix.preuve
    verifieur prix.preuve <programme> <code> <tests>

`confiance.txt` est ce que la machine de déploiement croit. Il s'installe d'avance, dans un endroit protégé :

    auditeur ssh-ed25519 AAAA...
    compilateur <hash affiché par empreinte>
    projet rosace
    version_minimum v0.0.1

L'empreinte du compilateur se relève chez l'auditeur, qui l'a relu et construit, jamais sur la CI : celle d'un
compilateur déjà piégé validerait tous ses binaires.

`version_minimum` augmente tout seule à chaque version acceptée. `verifieur` reçoit encore ses hash à la main.

## Dossiers

| Dossier | Rôle |
|---|---|
| `logo/` | Compilateur Logo et machine à tortue |
| `langage/` | Langage des tests prouvés |
| `methodes/` | Les programmes qui tournent dans la zkVM, dont un compilateur piégé pour les attaques |
| `auditer.py` | Côté auditeur : signe un tag |
| `prouveur/` | Côté CI : `compiler`, `prouveur`, et `pirate` et `compiler_piege` pour les attaques. Côté auditeur : `empreinte` |
| `verifieur/` | Côté déploiement : `dessiner` et `verifieur` |

## Travaux proches

- [Ron et Monperrus, 2026](https://arxiv.org/abs/2602.11887) : même principe, avec RISC Zero et un vrai compilateur C,
  ChibiCC. Ce projet y ajoute la source approuvée par un tag signé, le refus des anciennes versions et une preuve
  compressée, mais pour un langage bien plus petit.
- [Hugenroth et al., 2025](https://arxiv.org/abs/2505.02521) : compilation attestée par une enclave matérielle.
- [SLSA](https://slsa.dev) : attestations signées par la plateforme de build.

## Limites

- Projet d'apprentissage : ni audité, ni fait pour la production. Les langages prouvés sont minuscules.
- Si la source est secrète : le binaire reste lisible, et le hash d'une source courte ou prévisible peut se deviner
  en essayant. Il faudrait y ajouter du hasard.
- Clé de l'auditeur volée, ou `confiance.txt` modifiable par un pirate : tout est perdu. Rien n'est prévu pour
  changer de clé.
- Le hash des programmes prouvés dépend de leur compilation. Pour que chacun le retrouve, il faut un build
  reproductible, à comparer sur plusieurs machines (RISC Zero propose Docker pour ça) ; ce n'est pas fait ici.
- Tout repose sur RISC Zero : la version 3.2.0 corrige des failles des versions précédentes.
