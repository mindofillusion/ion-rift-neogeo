# Ion Rift 08 · Organisation du code Rust

[Compilation](../../docs/Compilation.md) · [Tests](../../docs/Tests.md) · [Manuel](../../Jouer.md)

Le générateur prépare les tuiles des décors. Chaque secteur dispose de 832 vues. Les portions extérieures partagent la chaussée et les ouvrages d’art, avec des palettes et panoramas propres à chaque secteur. Pendant la partie, le 68000 calcule les déplacements, les projections dynamiques, les contacts, les tirs et la composition des sprites.

| Pour intervenir sur… | Fichiers |
| --- | --- |
| Course, direction et contacts | [main.rs](main.rs), [sim.rs](sim.rs), [settings.rs](settings.rs) |
| Tracé et raccordements | [course.rs](course.rs), [junction.rs](junction.rs), [panorama.rs](panorama.rs) |
| Stations, barème et portiques | [gates.rs](gates.rs), [station.rs](station.rs), [gantry.rs](gantry.rs) |
| Affichage, accueil, annonces | [display.rs](display.rs), [front.rs](front.rs), [announcer.rs](announcer.rs) |
| Génération des ressources et assemblage | [bake.rs](bake.rs), [cart.rs](cart.rs), [build.sh](build.sh) |

Quatre profils d’adversaires règlent le seuil de réaction, la distance de verrouillage, l’amplitude, le pas et l’intervalle entre deux pas. Le véhicule choisit un côté selon la position du joueur, s’écarte progressivement et garde sa ligne au croisement. Une même voie sert au dessin, à la visée et aux contacts.

Les bibliothèques voisines correspondent au profil historique. Voir les exemples de [course](../ir68_race/README.md) et de [stations](../ir68_checkpoint/README.md). Pour la compilation actuelle, utiliser les versions du [dépôt IR68](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo/port).

Les scripts historiques de capture et de comparaison dans ce dossier utilisent l’atelier complet, dont les archives de la 07. Les commandes de cette livraison sont regroupées dans [tools](../../tools).
