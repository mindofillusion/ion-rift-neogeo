# Ion Rift sur Neo Geo · 08

**Français** · [English README](README.en.md) · [Guide de jeu](Jouer.md) · [Player guide](Playing.md)

**[Télécharger Ion-Rift-08-IR68.neo](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08-IR68.neo)** · [Empreintes SHA-256](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/SHA256SUMS.txt)

**Ion Rift est une conversion non officielle pour Neo Geo AES et MVS de [S.T.U.N. Runner](https://www.arcade-museum.com/Videogame/s-t-u-n-runner), sorti sur borne d’arcade en 1989 chez Atari Games.** Cette réécriture en Rust avec IR68 reprend la conduite sur les parois, les tirs et les ondes de choc sur un tracé inédit de quatre secteurs.

Gravis les parois des tunnels, esquive le trafic et utilise l’onde de choc pour te dégager. Tu as vingt secondes au départ. Chaque station franchie t’en donne onze de plus.

![Le tracé d’Ion Rift, de Red Canyon à Green Rift](docs/images/Secteurs.png)

## Prendre le départ

Ouvre le fichier `.neo` dans un émulateur compatible, avec ton propre BIOS. Choisis la vitesse normale. Les archives « Source code » contiennent les sources du jeu.

| Au titre | En course |
| --- | --- |
| **Start** · Départ avec bilan à chaque station | **← →** · Piloter et monter sur les parois |
| **A** · Course continue, mêmes primes | **A** · Maintenir pour tirer |
| **B** · Cinq meilleurs scores de la session | **B** · Utiliser une charge d’onde de choc |
| **D** · Entraînement dans Green Rift | **C** · Diagnostic, une image sur trois |

![Bilan en station](docs/images/Station.png)

## Ce que change cette compilation

Ion Rift 08 est recompilé avec [IR68 `73d962b`](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo) et ses bibliothèques Rust. Le code compilé gagne 60 octets. Les deux cartouches gardent la même taille.

Sur Geolith à 12 MHz, les dix parcours comparés donnent **29 882 images identiques** et les mêmes commandes sonores aux mêmes images. Le signal audio diffère légèrement dans neuf parcours. La course continue dure 59,558 s avec les commandes du test. Le jeu reste à vérifier sur console et borne physiques.

- [Bilan des tests et limites](docs/Tests.md) · [Résultats au format JSON](validation/TNR.json)
- [Compiler les deux versions](docs/Compilation.md) · [Code Rust](port/ionrift8) · [Paramétrer les stations](port/ir68_checkpoint)
- [ROM 08 de référence](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08.neo) pour reproduire le comparatif

## La borne d’origine

Atari Games a développé et commercialisé *S.T.U.N. Runner* en 1989. [Ed Rotberg a dirigé le projet et conçu le jeu](https://www.arcadeattack.co.uk/andrew-burgess/). Andrew Burgess a notamment travaillé sur l’interface, l’outil de création des tunnels et le comportement des véhicules.

<a href="https://www.flickr.com/photos/52259888@N00/7306404130"><img src="docs/images/STUN-Runner-1989.jpg" width="360" alt="Borne assise rouge de S.T.U.N. Runner avec son siège et son manche de pilotage"></a>

Photo [*STUN Runner 1*](https://www.flickr.com/photos/52259888@N00/7306404130) par [dan10things](https://www.flickr.com/photos/52259888@N00/), reproduite sans modification. La licence [CC BY-NC-SA 2.0](https://creativecommons.org/licenses/by-nc-sa/2.0/) s’applique uniquement à cette photographie.

## Crédits de la conversion Neo Geo

Projet indépendant dirigé par [mindofillusion](https://github.com/mindofillusion), développé avec Codex, l’agent de programmation d’OpenAI. Le tracé, les graphismes et les annonces sont propres à Ion Rift. Projet sans affiliation avec Atari ou SNK. Aucun BIOS fourni.

## Licence

Le code et la documentation propres à Ion Rift sont distribués sous [licence MIT](LICENSE). Les éléments de tiers conservent leurs conditions respectives, notamment la photographie de la borne par dan10things, sous [CC BY-NC-SA 2.0](https://creativecommons.org/licenses/by-nc-sa/2.0/).
