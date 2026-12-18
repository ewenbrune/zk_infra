# Prouver que des tests passent, sans montrer le code ni les tests

| Dossier | Rôle |
|---|---|
| `langage/` | Mini-langage : lit le code et les tests, puis les exécute |
| `methodes/interprete/` | Le programme prouvé, qui tourne dans la zkVM (RISC Zero 3.2.0) |
| `prouveur/` | Côté CI : fabrique la preuve. Contient aussi `pirate`, pour les attaques |
| `verifieur/` | Côté déploiement : ne voit que la preuve et trois hash |
| `exemple/` | Un code et ses trois tests |

## Lancer

Sous Linux, l'essai complet, attaques comprises (environ 1 min) : `python3 essai.py`

À la main, une fois l'essai passé (les programmes sont dans `~/.cache/preuve-tests/release`) :

    prouveur exemple/prix.code exemple/prix.tests prix.preuve
    verifieur prix.preuve <programme> <code> <tests>

`prouveur` affiche les trois hash. En vrai, `verifieur` doit les recevoir d'ailleurs que de la CI,
par exemple d'un tag signé par l'auditeur.

## Limites

- Le langage prouvé est minuscule : des fonctions sur des entiers. Ce n'est pas du Rust ni un vrai build.
- Le hash d'un code court ou prévisible peut se deviner en essayant. Il faudrait y ajouter du hasard.
- Le hash du programme dépend de la compilation. Pour que chacun le retrouve, il faut un build reproductible
  de l'interpréteur (RISC Zero le propose avec Docker) ; ce n'est pas fait ici.
- Tout repose sur RISC Zero : la version 3.2.0 corrige des failles des versions précédentes.
- Projet d'apprentissage : ni audité, ni fait pour la production.
