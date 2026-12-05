# Corex Suite

Lanceur d'applications pour Windows, en **Rust pur + API Win32** (crate `windows-sys`).
Un seul `.exe`, sans DLL ni runtime. Le catalogue vient de [corexinstitut.netlify.app](https://corexinstitut.netlify.app).

## Fonctionnalités

- Fenêtre sans bordure aux coins arrondis, barre de titre personnalisée avec la barre de recherche intégrée
- Thème sombre chaleureux (dégradés ambrés) et confirmation avant chaque installation
- Applications rangées par sections : Épinglées, Outils, Jeux, IA
- Chaque card : version, lien GitHub, icône, nom, plateforme, Installer / Lancer, Épingler, menu « ··· ». La description est à droite, hors de la card
- **Installation intégrée** (sans ouvrir le navigateur) :
  - `.exe` d'installation : téléchargé dans `%TEMP%\CorexSuite` puis lancé, l'utilisateur continue l'installation
  - `.zip` / `.exe` portable : téléchargé, décompressé dans `%LOCALAPPDATA%\Programs\<App>`, puis ajouté au menu Démarrer (recherche Windows)
  - Ultra Booster (extension) : ouvre la page de téléchargement, l'utilisateur installe lui-même
- Détection des apps déjà installées (liste des programmes installés de Windows, menu Démarrer, Bureau, Program Files, AppData, Téléchargements) : le bouton devient **LANCER**. Si une app n'est pas trouvée, « Définir l'emplacement… » dans le menu « ··· »
- Raccourcis : Ctrl+Retour arrière / Ctrl+Suppr vide la recherche, Ctrl+A, Ctrl+F, zoom avec Ctrl+molette ou Ctrl +/−/0
- Désinstallation depuis le menu « ··· » pour les apps installées par Corex Suite
- Épingles sauvegardées dans `%APPDATA%\CorexSuite\pins.txt`

## Icône

L'icône est dans `assets/icon.ico` ; `build.rs` l'intègre à l'exe (crate `winresource`).

## Compiler

```powershell
cargo build --release
```

L'exe se trouve dans `target\release\corex-suite.exe`.

## Ajouter une application

Ajoute une ligne `app(...)` dans le tableau `APPS` de `src/main.rs`, avec son type (`Kind::Setup`, `Zip`, `Exe`, `Store`, `Web`) et sa catégorie (0 Outils, 1 Jeux, 2 IA), puis augmente la taille du tableau.

## Licence

MIT
