# Pegel

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md)

> **Pegel est gratuit.** La source officielle est **https://github.com/Valen-projects/pegel**.
> Si vous avez payé pour Pegel : vous pouvez l’y obtenir gratuitement.

Un lecteur de musique open source, compact et rapide, dans l’esprit des lecteurs de bureau classiques de la fin des années 90 : un lecteur avec afficheur lumineux, titre défilant et barres de spectre, ainsi qu’une playlist, un égaliseur et une bibliothèque dans des fenêtres séparées que vous pouvez disposer librement et accrocher entre elles. Le design est original, moderne et facile à lire.

![Pegel avec lecteur, égaliseur, playlist et bibliothèque](bilder/pegel-fr.png)

> **Version 0.2.0** – la première version publiée. Développée et testée sous **Linux**. Le **paquet Windows n’a pas encore été testé** – vos retours sont les bienvenus.

## Télécharger et installer

Tous les paquets sont disponibles gratuitement sous **[Releases](https://github.com/Valen-projects/pegel/releases/latest)**.

### Linux

- **AppImage** – un seul fichier, sans installation : rendez-le exécutable (`chmod +x Pegel_*.AppImage` ou dans le gestionnaire de fichiers, sous « Propriétés ») et lancez-le.
- **.deb** pour Debian 12, Ubuntu 22.04, Linux Mint 21 et versions plus récentes.
- **.rpm** pour Fedora, openSUSE et systèmes similaires.

Pour Opus, WMA et Jellyfin, Pegel a aussi besoin du programme **FFmpeg** (paquet `ffmpeg`), généralement déjà installé.

### Windows (non testé)

`Pegel_…_x64-setup.exe` est prévu pour Windows 10 et 11 (64 bits) et ne demande pas de droits d’administrateur. FFmpeg est inclus. **Cette version a seulement été compilée, elle n’a encore jamais été essayée sur un PC Windows.** Si Pegel vous empêche de cliquer quelque part, quittez-le avec **Alt+F4** ou le Gestionnaire des tâches.

Windows signalera sans doute un éditeur inconnu, car le programme n’a pas de signature payante. Ne téléchargez donc Pegel que depuis la source officielle ci-dessus. Que cela fonctionne ou non, dites-le dans les [Issues](https://github.com/Valen-projects/pegel/issues).

### Langue

Pegel existe en **anglais, allemand, espagnol et français**. Au tout premier démarrage, il est en anglais. Pour changer : en haut de la fenêtre d’informations ou dans le menu (bouton palette) → **Langue (Language)**. Pegel retient votre choix, même après une mise à jour. La musique continue pendant le changement.

### Mises à jour

L’**AppImage** peut se mettre à jour elle-même. Peu après le démarrage, Pegel demande à GitHub s’il existe une nouvelle version. Si c’est le cas, un message apparaît dans l’afficheur et **Installer la mise à jour …** en haut du menu. C’est seulement alors que Pegel la télécharge, vérifie sa signature numérique et redémarre. La recherche peut être désactivée : menu → **Réglages** → **Rechercher les mises à jour au démarrage**. Les autres paquets se mettent à jour en installant la nouvelle version par-dessus l’ancienne.

### Signaler un problème

Merci de signaler les erreurs et les souhaits dans les [Issues](https://github.com/Valen-projects/pegel/issues) : quel système, quel paquet, ce que vous avez fait et ce qui s’est passé.

## Charger de la musique et playlist

Cliquez sur l’**icône de dossier** dans le lecteur et choisissez votre dossier de musique. Pegel y cherche, sous-dossiers compris, les fichiers **MP3, FLAC, OGG, M4A (AAC et ALAC), WAV, AIFF, Opus et WMA** et lit le titre, l’artiste, l’album et la durée. Si ces informations manquent, Pegel utilise le nom du fichier (par exemple « Artiste - Titre.mp3 »). Les dossiers cachés sont ignorés.

**Pegel retient la playlist** avec toutes ses modifications et la recharge au démarrage suivant. Les fichiers qui n’existent plus sont écartés.

Dans la playlist :

- **+ Ajouter :** ajouter des fichiers ou des dossiers à la fin. Ou remplacer la liste : ouvrir un dossier ou un fichier playlist (M3U).
- **Glisser-déposer :** glissez des fichiers et des dossiers du gestionnaire de fichiers dans la playlist. Ils arrivent exactement là où vous les déposez. Déposés sur le lecteur, ils sont ajoutés à la fin et lus aussitôt.
- **Sélectionner :** un clic sélectionne un titre, **Ctrl**+clic ajoute des titres un par un, **Maj**+clic sélectionne une plage, **Ctrl+A** sélectionne tout.
- **Réorganiser :** glissez les titres sélectionnés à un autre endroit. Une ligne indique où ils arriveront.
- **− Retirer :** retirer la sélection (aussi avec la touche **Suppr**), tout sauf la sélection, les titres illisibles ou toute la liste.
- **Liste :** enregistrer comme fichier playlist (M3U), trier par artiste, titre, album ou dossier, inverser l’ordre.
- **Rechercher :** tapez dans le champ de recherche en haut (ou **Ctrl+F**). La liste n’affiche plus que les titres correspondants. **Entrée** lit le premier résultat, **Échap** efface la recherche.

La musique continue pendant les modifications. Si vous retirez le titre en cours, il est lu jusqu’au bout, puis vient le titre qui a pris sa place.

## Lecture

- **Double-cliquez** sur un titre de la playlist (ou sélectionnez-le et appuyez sur **Entrée**) pour le lire.
- **Lecture** démarre le titre sélectionné ou reprend après une pause. Si un titre est déjà en cours, il recommence au début.
- **Pause** interrompt la lecture et la reprend au deuxième clic. **Stop** l’arrête et revient au début.
- **Suivant** passe au titre suivant. **Précédent** revient au début du titre ou, pendant les 3 premières secondes, au titre précédent.
- La **barre de progression** permet d’aller à un endroit du titre. Le **volume** est mémorisé.
- À la fin d’un titre, le suivant démarre automatiquement. Les fichiers illisibles sont ignorés et barrés dans la playlist.
- **Reprendre là où vous vous étiez arrêté :** Pegel retient le titre et la position. Au démarrage suivant, le titre est prêt à cet endroit, en pause – **Lecture** reprend à partir de là. (Rien ne démarre tout seul.) Pour désactiver : menu → **Réglages** → **Au démarrage, reprendre là où je m’étais arrêté**.
- **Opus et WMA** sont lus avec le programme **FFmpeg**, généralement déjà installé sous Linux (sinon, installez le paquet `ffmpeg`) et inclus sous Windows. S’il manque, Pegel vous le dit au moment de la lecture.
- **Qualité sonore :** les formats sans perte comme FLAC sont lus sans perte, y compris en 24 bits et à des fréquences d’échantillonnage élevées. Si un fichier n’a pas la même fréquence que le périphérique de sortie (cas typique : musique à 44,1 kHz, système à 48 kHz), Pegel la convertit avec une méthode de haute qualité (rééchantillonnage FFT, comme dans les logiciels de studio) – propre jusque dans les notes les plus aiguës. Si les fréquences correspondent, les données passent sans modification.
- **Volume uniforme (ReplayGain) :** beaucoup de fichiers contiennent une valeur indiquant leur niveau sonore par rapport aux autres (écrite par exemple par les logiciels d’extraction ou d’étiquetage). Pegel s’en sert pour égaliser le volume, vous n’avez donc pas à le régler à chaque titre. Menu → **Réglages** → **Volume uniforme** :
  - **Automatique** (par défaut) : les albums gardent leur équilibre – un interlude calme reste calme. En lecture aléatoire, chaque titre est traité séparément.
  - **Tous les titres au même volume** ou **Tous les albums au même volume**.
  - **Désactivé**.
  Le volume n’est augmenté que dans la mesure où rien ne sature. Les titres sans cette valeur restent tels quels.
- **Pochette :** si un titre a une pochette, Pegel l’affiche à gauche de l’afficheur du lecteur (plus petite si le lecteur est étroit, pas du tout s’il est très étroit), en bas à gauche de la bibliothèque pour le titre ou l’album sélectionné, et dans les commandes multimédias du système. Pegel prend d’abord l’image intégrée au fichier, sinon une image du même dossier comme `cover.jpg`, `folder.jpg` ou `front.jpg` (aussi `.png`, majuscules ou minuscules). Des copies réduites sont conservées dans le dossier de données, sous `covers/`, pour aller plus vite la fois suivante.

### Lecture aléatoire et répétition

- **Lecture aléatoire** (bouton aux flèches croisées ou touche **S**) mélange la playlist comme un jeu de cartes : chaque titre passe une fois avant que quelque chose se répète. **Précédent** ramène au titre réellement lu avant.
- **Répéter** (bouton à la flèche circulaire ou touche **R**) change à chaque appui : **non** → **toute la playlist** → **ce titre seulement** (un petit **1** apparaît sur le bouton) → non.
- Les deux réglages sont mémorisés.

### Raccourcis clavier

| Touche | Effet |
|---|---|
| Barre d’espace | lecture / pause |
| ← → | 5 secondes en arrière / en avant |
| ↑ ↓ | plus fort / moins fort |
| Z (ou Y) · X · C · V · B | précédent · lecture · pause · stop · suivant |
| S | lecture aléatoire oui/non |
| R | changer la répétition |
| Entrée | dans la playlist : lire le titre sélectionné |
| Suppr | dans la playlist : retirer les titres sélectionnés |
| Ctrl+A · Ctrl+F | dans la playlist : tout sélectionner · rechercher |

Dans la playlist, ↑ ↓ sélectionnent un titre. Les raccourcis sont désactivés pendant la saisie dans un champ.

### Touches multimédias

Les touches multimédias du clavier (**lecture/pause**, **suivant**, **précédent**, **stop**) commandent Pegel, même si un autre programme est au premier plan. Pour cela, Pegel s’enregistre auprès du système comme lecteur multimédia (sous Linux via l’interface standard MPRIS) ; le titre en cours apparaît alors aussi dans les commandes multimédias du bureau. Les **touches de volume** restent volontairement à l’ordinateur : vous y réglez le volume général, et celui de Pegel séparément dans le lecteur.

**Mettre en pause quand un autre programme joue :** si vous lancez par exemple une vidéo dans le navigateur, Pegel se met de lui-même en pause. Quand la vidéo est mise en pause ou se termine, ou que vous fermez l’onglet, Pegel reprend après environ 2 secondes – mais seulement s’il s’était mis en pause lui-même. Les courtes interruptions (les navigateurs signalent par exemple brièvement « en pause » quand on change d’onglet) n’ont pas d’effet. Ainsi, une seule chose joue à la fois et les touches multimédias commandent toujours ce qui est en cours. Pour désactiver : menu (bouton palette) → **Réglages** → **Mettre en pause quand un autre programme joue**.

## Bibliothèque

La bibliothèque est votre collection complète, indépendante de la playlist. Ouvrez-la avec **BIB** dans le lecteur.

- **Indiquer les dossiers de musique :** à gauche, sous « Sources », cliquez sur **Dossiers de musique**, puis sur **+ Ajouter un dossier de musique**. Pegel lit le dossier et ses sous-dossiers en arrière-plan. La progression s’affiche en bas à droite.
- **Rapide au démarrage suivant :** Pegel retient les informations lues. Au démarrage, il cherche seulement les fichiers nouveaux, modifiés ou supprimés. Si un dossier est momentanément inaccessible (p. ex. un disque externe), ses titres restent quand même dans la bibliothèque. **Relire** parcourt de nouveau tous les dossiers. **Retirer** enlève un dossier de la bibliothèque, sans toucher aux fichiers.
- **Vues :** **Tous les titres**, **Artistes**, **Albums**, **Genres** et **Écoutés récemment**. Un double-clic sur un artiste, un album ou un genre affiche ses titres. **← Retour** ou la touche retour arrière permet de revenir.
- **Trier :** cliquez sur l’en-tête d’une colonne ; un nouveau clic inverse l’ordre.
- **Rechercher :** le champ de recherche trouve titre, artiste, album, genre et année. Plusieurs mots affinent le résultat, p. ex. « björk 1997 ». **Ctrl+F** place le curseur dans le champ de recherche quand vous utilisez la bibliothèque.
- **Lire un titre :** un double-clic l’ajoute à la fin de la playlist et le lit aussitôt. Le reste de la playlist est conservé.
- **▶ Lire** remplace la playlist par la sélection, **+ Ajouter** place la sélection à la fin de la playlist. Si rien n’est sélectionné, cela s’applique à tout ce qui est affiché. La sélection fonctionne comme dans la playlist (Ctrl, Maj, Ctrl+A).

## Jellyfin

Si votre musique se trouve sur un serveur [Jellyfin](https://jellyfin.org), Pegel peut la lire depuis celui-ci et télécharger des titres.

- **Se connecter :** dans la bibliothèque, à gauche sous « Jellyfin », cliquez sur **Connexion**. Indiquez l’adresse du serveur (p. ex. `http://192.168.1.20:8096`), le nom d’utilisateur et le mot de passe, puis **Se connecter**. Pegel n’enregistre qu’une clé d’accès, pas votre mot de passe. **Se déconnecter** rend la clé invalide.
- **Parcourir et écouter :** **Tous les titres**, **Artistes**, **Albums** et **Genres** fonctionnent comme avec vos propres dossiers. La lecture, l’ajout et le double-clic aussi. Les titres sont diffusés dans leur qualité d’origine, sans conversion. Vous pouvez aussi vous déplacer dans le titre.
- **Télécharger :** sélectionnez des titres ou un album (ou ouvrez un album) et cliquez en bas sur **⤓ Télécharger**. Les titres téléchargés portent un ✓ et se trouvent sous **Téléchargés**. Ils sont lus même sans connexion au serveur ; Pegel utilise alors automatiquement le fichier.
- **Dossier de téléchargement :** par défaut `Jellyfin` dans le dossier de musique de votre compte ; modifiable sous **Connexion**. Les titres y sont rangés sous la forme `Artiste/Album/01 - Titre.flac`. **✕ Supprimer** (sous « Téléchargés ») efface le fichier. Sur le serveur, rien ne change.
- **Sans connexion :** la liste des titres est conservée depuis la dernière fois. Les titres non téléchargés sont ignorés à la lecture.
- **Actualiser la liste :** cela se fait à chaque démarrage. Pour récupérer tout de suite de nouveaux albums, utilisez **Recharger les titres** sous « Connexion ».
- Pour la lecture, Pegel a besoin de **FFmpeg** (comme pour Opus et WMA). L’ajustement de volume du serveur est utilisé si « Volume uniforme » est activé.

## Spectre

Pendant la lecture, 20 barres lumineuses dansent sous le temps dans le lecteur : les basses à gauche, les aigus à droite. Les traits clairs en haut montrent brièvement les derniers pics. Un **clic sur le spectre** le désactive puis le réactive. S’il est désactivé ou si le lecteur est replié, Pegel ne le calcule pas du tout.

## Égaliseur

Dix curseurs de 31 Hz (basses profondes) à 16 kHz (aigus fins) et, à gauche, la **préamplification**. Chaque curseur augmente ou réduit jusqu’à 12 dB. Le changement s’entend aussitôt, même au milieu d’un titre.

- **ON/OFF** active et désactive l’égaliseur. Les réglages sont conservés.
- **Glissez** un curseur, déplacez-le par pas de 1 dB avec la **molette**, ou remettez-le à 0 par un **double-clic**. La valeur s’affiche brièvement en haut à droite.
- **Préréglages** ouvre un menu : sous **Profils sonores**, les profils intégrés (Rock, Pop, Jazz, Classique, Électronique, Hip-hop, Plus de basses, Plus d’aigus, Écoute à faible volume, Casque, Petites enceintes, Voix et podcast), et sous **Mes préréglages**, ceux que vous avez enregistrés. Tout en bas, vous pouvez **enregistrer** le réglage actuel sous un nom de votre choix ; **Supprimer mes préréglages** les efface.
- Si vous augmentez beaucoup les curseurs, baissez un peu la préamplification, sinon le son peut saturer. Les profils intégrés en tiennent déjà compte.

Le spectre montre le son après l’égaliseur, c’est-à-dire ce que vous entendez.

## Skins (apparence)

Le bouton avec la **palette de couleurs** dans le lecteur (à côté de ↺) ouvre le menu. Les entrées avec ▸ ont des sous-menus : **Fenêtres**, **Skins Pegel**, **Mes skins**, **Skins classiques (.wsz)**, **Langue** et **Réglages**. Un clic sur un skin l’applique aussitôt ; Pegel retient votre choix.

Sept designs originaux de Pegel sont inclus : **Graphite** (par défaut), **Phosphor** (écran de terminal vert), **Cassette** (platine hi-fi chaleureuse, crème et noyer), **Polaire** (clair, avec afficheur LCD), **Neon**, **Abysses** et **Contraste élevé** (particulièrement lisible).

**Créer vos propres skins :**

1. Dans le menu, sous **Mes skins**, cliquez sur **Ouvrir le dossier des skins …**. Pegel y place le modèle `exemple.css`, qui contient toutes les couleurs avec de courtes explications.
2. Copiez le modèle, p. ex. sous le nom `mon-skin.css`, indiquez un nom de votre choix en haut après « Name: » et modifiez les couleurs. Vous pouvez supprimer les lignes inutiles : le design par défaut s’applique alors.
3. Dans le menu, sous **Mes skins**, cliquez sur **Recharger** et choisissez votre skin. Après chaque modification du fichier, il suffit de cliquer de nouveau sur **Recharger**.

Un skin ne change que les couleurs (et, si vous le souhaitez, les polices). N’utilisez que vos propres idées, pas de graphismes ni de designs d’autres programmes.

### Skins classiques (.wsz)

Pegel peut aussi afficher des skins classiques au format répandu `.wsz`. **Pegel n’en fournit aucun.** Si vous en avez un, ajoutez-le ainsi :

- dans le menu, sous **Skins classiques (.wsz)**, cliquez sur **Ajouter un skin classique …** et choisissez le fichier `.wsz`, **ou**
- glissez simplement le fichier `.wsz` du gestionnaire de fichiers sur une fenêtre de Pegel.

Pegel vérifie le fichier, en garde une copie dans le dossier des skins (sous-dossier `klassisch`) et applique aussitôt le skin. Le lecteur, l’égaliseur et la playlist sont alors dessinés avec les images du skin. Dans le lecteur : boutons, temps, titre défilant, volume, balance, barre de progression, mono/stéréo, lecture aléatoire/répétition et le spectre aux couleurs du skin. La playlist et la bibliothèque reprennent les couleurs de liste du skin.

- **Menu** dans le lecteur classique : le petit bouton en haut à gauche de la barre de titre. Sous **Fenêtres**, on y trouve aussi la playlist, l’égaliseur, la bibliothèque et les infos.
- **Balance :** le petit curseur à côté du volume déplace le son vers la gauche ou la droite. Il s’enclenche au milieu ; un double-clic le recentre.
- **Taille :** le menu propose **1×, 2×, 3×** sous **Taille**. Les skins classiques sont très petits (275 × 116 pixels), 2× est donc la valeur par défaut.
- **Égaliseur :** entièrement dessiné avec les images du skin – curseurs (glisser, molette, double-clic = 0 dB), **ON** l’active et le désactive, la courbe montre le réglage, **PRESETS** ouvre les préréglages. Le bouton **AUTO** n’a pas de fonction dans Pegel.
- **Playlist :** dans le cadre du skin. En bas à gauche, **+** (ajouter) et **−** (retirer) ouvrent les menus ; en bas à droite, le menu de la liste (enregistrer, ouvrir, trier) ; à côté, les petits boutons de commande, le nombre de titres, la durée totale et le temps de lecture.
- **La bibliothèque et les infos** reçoivent également le cadre et les couleurs du skin.

## Fenêtres

Le lecteur, l’égaliseur, la playlist et la bibliothèque sont des fenêtres séparées :

- **Déplacer :** glissez la barre de titre. Les fenêtres s’accrochent entre elles et au bord de l’écran.
- **Déplacer ensemble :** quand vous déplacez le lecteur, toutes les fenêtres accrochées suivent.
- **Afficher/masquer :** avec les boutons **EQ**, **PL** et **BIB** du lecteur ou avec **×** dans la barre de titre.
- **Replier :** avec le trait en haut dans la barre de titre ou un double-clic sur celle-ci. La fenêtre se réduit à sa barre de titre. Le lecteur peut seulement être replié, pas masqué.
- **Dans la barre des tâches :** le bouton avec le trait en bas dans le lecteur envoie Pegel et toutes ses fenêtres dans la barre des tâches. Un clic sur Pegel dans la barre des tâches ramène tout.
- **Redimensionner :** toutes les fenêtres, avec la poignée en bas à droite. Dans un lecteur plus grand, le spectre et le titre défilant grandissent aussi ; dans l’égaliseur, les curseurs s’allongent. Le lecteur et l’égaliseur ne peuvent pas être plus petits que leur taille de base. Les fenêtres accrochées en dessous ou à droite suivent. Les bords s’alignent sur les autres fenêtres et sur le bord de l’écran, il est donc facile de donner à la playlist exactement la largeur du lecteur. Maintenez **Maj** pour désactiver cet alignement.
- **Rétablir :** le bouton ↺ du lecteur rétablit la disposition par défaut.
- **Infos :** le bouton **INFO** du lecteur affiche ce manuel. Il s’ouvre de lui-même au tout premier démarrage.
- **Quitter :** le bouton **⏻** en haut à droite du lecteur.

Les positions et la visibilité sont mémorisées.

## Prévu

- une autre source de musique : Navidrome
- une application Android avec une interface adaptée

## Pour les développeurs

La compilation et la structure de Pegel sont décrites dans le [README en anglais](README.md).

## Licence

Titulaire des droits : **Valen-Projects** (contact via les [Issues](https://github.com/Valen-projects/pegel/issues)).

[GPL-3.0-or-later](LICENSE), sans conditions supplémentaires.

- Vous pouvez utiliser, modifier et partager Pegel librement. Si vous partagez des versions modifiées, elles doivent également être sous GPL, avec le code source ouvert.
- Seul le texte de la licence fait foi.

Pegel contient des composants d’autres projets libres ; leurs licences se trouvent dans [DRITTANBIETER-LIZENZEN.txt](DRITTANBIETER-LIZENZEN.txt).

Pegel est un projet indépendant. Il n’a aucun lien avec d’autres lecteurs de musique et n’utilise ni noms, ni logos, ni graphismes de tiers.
