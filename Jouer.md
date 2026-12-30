# Ion Rift 08 • NeoGeo

[Télécharger la ROM](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08-IR68.neo) · [English](Playing.md)

Ouvre la ROM à vitesse normale dans un émulateur compatible avec ton BIOS AES ou MVS.

![Accueil](docs/images/Accueil.png)

## Prendre le départ

| Commande | Fonction |
| --- | --- |
| Start au titre | Stations avec bilan et reprise automatique |
| A au titre | Course continue avec les mêmes gains, sans arrêt |
| B au titre | Voir les cinq records de la session |
| D au titre | S’entraîner sur la paroi du dernier secteur, hors classement |
| Gauche et droite | Se déporter et monter sur les parois |
| A maintenu | Tirer |
| B pendant la course | Déclencher une onde de choc si une charge est disponible |
| C | Basculer entre l’affichage normal et le mode de diagnostic à un affichage sur trois |
| Haut et bas au classement | Changer la lettre sélectionnée |
| Gauche et droite au classement | Choisir l’une des trois initiales |
| A ou Start après la course | Valider et revenir au titre |

La vitesse augmente automatiquement. Les véhicules gris sont des adversaires. Les navettes orange et turquoise sont du trafic neutre. Les chevrons activent le turbo. Les étoiles rapportent des points et six prises successives rechargent l’onde de choc.

La course débute avec six points de coque et vingt secondes. Chaque station ajoute onze secondes, 75 points, une charge et jusqu’à deux points de coque. La ligne d’arrivée vaut 75 points. Quatre adversaires détruits accordent une seconde. Atteindre la dernière ligne avant la fin du temps et avant de perdre toute la coque. Le jeu inscrit les cinq meilleurs résultats de la session, y compris les parties interrompues par une défaite. À score égal, la première performance garde sa place. La table est réinitialisée au redémarrage du jeu.

## Reconnaître une station

À 420 m du poste, un message annonce le numéro de la station. Le linteau se lève et une ligne rouge et blanche matérialise la limite. Le jeu valide le franchissement à la distance prévue, même sur une paroi. Le portique est un repère sans collision. Une voix annonce la fin du secteur. Le bandeau jaune confirme le temps ajouté.

Avec **Start**, un écran récapitule les gains, la réparation réellement appliquée, les étoiles collectées et l’état de la coque. La barre de reprise dure 144 rafraîchissements, environ 2,43 secondes. Le chrono, les adversaires et les tirs restent figés. Le jeu reprend seul. Avec **A**, les mêmes gains s’appliquent en roulant.

![Bilan en station](docs/images/Station.png)

## Le tracé d’Ion Rift

| Départ | Secteur | Particularité |
| --- | --- | --- |
| 0 m | Red Canyon | Virages progressifs, canyon au couchant |
| 4 096 m | Ice Bridge | Contre-virages et relief enneigé |
| 8 192 m | Night City | Fortes variations de pente, ville de nuit |
| 12 288 m | Green Rift | Enchaînement de lacets, anneau et damier d’arrivée |
| 16 384 m | Arrivée | Résultat puis saisie des initiales |

![Classement](docs/images/Classement.png)
