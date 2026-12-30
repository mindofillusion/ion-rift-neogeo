# Tests de non-régression · Ion Rift 08

[Rapport JSON](../validation/TNR.json) · [Audit VRAM](../validation/VRAM.json) · [Reproduction](Compilation.md)

Le même code du jeu est compilé avec deux versions des outils et bibliothèques. La référence reproduit la ROM 08 archivée octet pour octet. La seconde utilise [IR68 `73d962b`](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo). Deux constructions indépendantes ont produit les mêmes empreintes et le même rapport.

| Mesure | Référence 08 | IR68 actuel |
| --- | ---: | ---: |
| Programme compilé `rust.bin` | 982 518 octets | 982 458 octets |
| Fichier .neo | 53 743 616 octets | 53 743 616 octets |
| Course continue | 3 525 pas | 3 525 pas |
| Durée continue | 59,558400 s | 59,558400 s |
| Durée avec stations | 66,857472 s | 66,857472 s |
| Score de victoire | 2 130 | 2 130 |

## Ce qui a été comparé

Le banc Geolith instrumenté émule le 68000 à 12 MHz sur AES et MVS, avec 202 752 cycles par rafraîchissement. Les durées viennent de l’horloge émulée. Elles ne mesurent ni la marge CPU ni les performances du PC. Les 60 octets gagnés ne prouvent aucun gain de vitesse.

| Scénario par système | Images par ROM et système | Vérification |
| --- | ---: | --- |
| Course continue | 3 777 | Quatre secteurs, arrivée, initiales et nouvelle partie |
| Stations | 4 209 | Trois pauses de 144 rafraîchissements et mêmes gains |
| Défaite | 2 737 | Deux stations, 310 points et reprise |
| Entraînement court | 441 | Déplacement sur paroi |
| Diagnostic | 3 777 | Affichage réduit, simulation conforme au mode continu |

Pour chaque paire, les empreintes des commandes et du flux de pixels 320 × 224 coïncident. Les **29 882 images** comptent chaque rafraîchissement depuis le démarrage du jeu, y compris les écrans fixes et les répétitions. Les traces de course, de trafic et de déplacement des adversaires concordent pour les parcours complets. Les six parcours standard correspondent aussi aux [traces archivées](../validation).

Quatre sessions supplémentaires, une par ROM et par système, vérifient les cinq emplacements du tableau, l’entraînement hors classement, la saisie des initiales et l’ordre des ex æquo. Ces sessions sont exclues du décompte d’images.

## Écart audio

Les **2 984 commandes** envoyées au Z80 ont les mêmes valeurs, dans le même ordre et aux mêmes rafraîchissements. Les données de la cartouche après le premier Mio du programme sont identiques. Les échantillons PCM diffèrent sur neuf des dix paires. Seul l’entraînement MVS est strictement identique.

Le test compare aussi le niveau efficace du signal et son évolution par blocs de 1 024 échantillons stéréo. L’écart de niveau global reste inférieur à 0,05 % sur chaque parcours. La corrélation minimale des enveloppes vaut 0,9999256. Les seuils de surveillance choisis pour les prochaines compilations sont un écart maximal de 1 % et une corrélation d’au moins 0,999. Ces mesures ne garantissent pas une identité à l’écoute.

## Bibliothèques, compilateur et limites

- 52 tests des bibliothèques actuelles et de l’adaptateur assembleur, 38 avec les sources archivées. Quatre exemples Rust de course et de stations passent avec IR68 actuel.
- 361 tests de la bibliothèque 3D réussis dans chacune des deux configurations, standard et `ir68_frontier`. La seconde demande des données externes. Le banc de compilation 3D valide ses 24 tests et les sondes de caméra et de transformation.
- Les huit tests de l’analyseur VRAM passent. Il reconnaît 233 sites d’écriture dans l’objet ELF du jeu et deux dans le démarrage sans signaler de risque. [Limites de l’analyse statique](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo/port/ir68_codegen/vram68.md).
- Plafond calculé de 95 colonnes de sprites par ligne. Aucune validation sur AES ou MVS physique. Les essais ne couvrent pas toutes les trajectoires possibles.
