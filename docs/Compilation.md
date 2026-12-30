# Compiler Ion Rift 08

Pour jouer, [télécharger la ROM compilée](https://github.com/mindofillusion/ion-rift-neogeo/releases/download/IR08-73d962b/Ion-Rift-08-IR68.neo). Les sources sont organisées pour un atelier Linux x86-64 équipé du kit IR68. Le kit de compilation et le banc Geolith instrumenté sont externes.

## Profils

- `current` utilise le jeu de [port/ionrift8](../port/ionrift8) avec le compilateur **et les bibliothèques** de [la révision validée d’IR68](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo). C’est le profil par défaut.
- `reference` superpose les sources de [port](../port) et les deux modules historiques [compiler.py](../compat/compiler.py) et [flags68.py](../compat/flags68.py) à une copie de la même révision. Ce profil reproduit la ROM 08 initiale.

## Construction

Le profil testé utilise rustc 1.85.1, LLVM 19, Python 3.13, llvmlite, NumPy, Pillow, VASM et les binutils GNU m68k. Le [script](../tools/build.sh) vérifie la présence des métadonnées Rust m68k, du sysroot et des objets de vérification du 68000. Voir [la préparation du kit](https://github.com/mindofillusion/ir68/tree/73d962b97e67491394afe46ae8df6d2de7923fad/neogeo). Pour les objets de vérification placés ailleurs, renseigner `IR68_M68K_INCLUDE`, `IR68_M68K_CPU` et `IR68_M68K_OPS`.

Depuis la racine du dépôt Ion Rift, adapter le chemin du kit puis lancer les commandes suivantes.

```bash
export IR68_KIT=/chemin/absolu/vers/atelier-ir68
export IR68_REPO="$PWD/../ir68-73d962b"
git clone https://github.com/mindofillusion/ir68.git "$IR68_REPO"
git -C "$IR68_REPO" checkout --detach 73d962b97e67491394afe46ae8df6d2de7923fad
bash tools/build.sh current
bash tools/build.sh reference
```

Chaque appel crée un dossier temporaire distinct et affiche son chemin. Il contrôle les boucles de projection après liaison, analyse les écritures VRAM du programme et du démarrage, puis vérifie la ROM avec [SHA256SUMS.txt](../SHA256SUMS.txt). Une modification volontaire des sources peut modifier cette empreinte. Examiner la ROM produite avant d’adopter une nouvelle référence.

## Rejouer les tests

Avec Python 3 et rustc sur la machine hôte, `python3 tools/test.py` teste les bibliothèques archivées sans émulateur. Passer le chemin de la construction actuelle pour tester les bibliothèques du nouveau kit.

```bash
CURRENT=/tmp/chemin-affiche-par-current
REFERENCE=/tmp/chemin-affiche-par-reference
python3 tools/test.py "$CURRENT"
bash tools/regression.sh "$REFERENCE" "$CURRENT"
```

La dernière commande requiert l’atelier complet avec son environnement, GCC, le code de Geolith, les modules de test locaux `lab/work/audio29`, `ir68lists`, `ir68v14`, `nas24`, `nas25` et les BIOS AES et MVS de l’utilisateur. Elle compile une copie temporaire du banc pour relever les commandes du Z80. Les deux cartouches sont pilotées par les entrées de la manette. Les traces et le son brut restent dans les dossiers de construction. Le bilan est écrit dans `$CURRENT/TNR.json`.

Pour contrôler les résultats sans le banc, consulter [le bilan](Tests.md), [les traces de référence](../validation) et [le comparateur](../tools/compare.py). Les scripts historiques de création de vidéos dans le dossier du jeu ont d’autres dépendances et ne sont pas utilisés par cette procédure.
