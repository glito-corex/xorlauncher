# Corex Suite

Lanceur d'applications pour Windows, en **Rust pur + API Win32** (crate `windows-sys`).
Un seul `.exe`, sans DLL ni runtime. Le catalogue vient de [corexinstitut.netlify.app](https://corexinstitut.netlify.app).

## Fonctionnalités

- Cards façon « app suite » : version, lien GitHub, icône, nom, plateforme, Installer, Épingler, menu « ··· »
- Description affichée à droite de chaque card, hors de la card
- Recherche, tri (ordre du site / nom / épinglées d'abord), défilement à la molette
- Épingles sauvegardées dans `%APPDATA%\CorexSuite\pins.txt`
- Thème sombre, compatible haute résolution (DPI)

## Compiler

```powershell
cargo build --release
```

L'exe se trouve dans `target\release\corex-suite.exe`.

## GitHub Actions

Le workflow `.github/workflows/build.yml` compile à chaque push et publie l'exe en artefact.
Pour publier une release avec l'exe attaché :

```bash
git tag v1.0.0
git push origin v1.0.0
```

## Ajouter une application

Ajoute une entrée dans le tableau `APPS` de `src/main.rs` (et augmente la taille du tableau).

## Licence

MIT
