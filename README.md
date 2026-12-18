# Preuves ZK pour une CI

Deux démonstrations avec la zkVM RISC Zero 3.2.0. Dans les deux cas, celui qui vérifie ne voit jamais la source.

1. **Compilation prouvée** : « ce binaire vient bien de la source approuvée ».
2. **Tests prouvés** : « ces tests approuvés passent sur ce code approuvé ».

## 1. Compilation prouvée, en mini-Logo

    source.logo (secrète) --> compilateur, dans la zkVM --> binaire + preuve
    binaire + preuve --> vérifieur --> la tortue dessine, ou refus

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

    python3 essai_logo.py                            # dessine rosace.svg
    python3 essai_logo.py exemple/arbre.logo arbre.svg
    python3 essai.py

À la main, les programmes sont dans `~/.cache/preuve-tests/release` :

    compiler source.logo dessin.bin dessin.preuve
    dessiner dessin.bin dessin.preuve <programme> <source> dessin.svg
    prouveur prix.code prix.tests prix.preuve
    verifieur prix.preuve <programme> <code> <tests>

`compiler` et `prouveur` affichent les hash. En vrai, celui qui vérifie doit les recevoir d'ailleurs que de la CI,
par exemple d'un tag signé par l'auditeur.

## Dossiers

| Dossier | Rôle |
|---|---|
| `logo/` | Compilateur Logo et machine à tortue |
| `langage/` | Langage des tests prouvés |
| `methodes/` | Les deux programmes qui tournent dans la zkVM |
| `prouveur/` | Côté CI : `compiler`, `prouveur`, et `pirate` pour les attaques |
| `verifieur/` | Côté déploiement : `dessiner` et `verifieur` |

## Limites

- Projet d'apprentissage : ni audité, ni fait pour la production. Les langages prouvés sont minuscules.
- Le binaire reste lisible : la preuve cache la source, pas ce que fait le programme.
- Le hash d'une source courte ou prévisible peut se deviner en essayant. Il faudrait y ajouter du hasard.
- Les hash attendus se donnent encore à la main : il manque la signature de l'auditeur.
- Le hash des programmes prouvés dépend de leur compilation. Pour que chacun le retrouve, il faut un build
  reproductible (RISC Zero le propose avec Docker) ; ce n'est pas fait ici.
- Tout repose sur RISC Zero : la version 3.2.0 corrige des failles des versions précédentes.
