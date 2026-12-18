# VIR-32 — Persistance Windows

**Blue Team** · Analyse hors ligne indépendante de VIR-29 · [Rapport de tests](../tests/VIR-32_test_report.md)

## Analyse locale

Depuis la racine du dépôt, utiliser le projet Rust autonome avec un export XML UTF-8 de 32 Mio maximum (racine `Event` ou `Events`). Les fichiers EVTX binaires ne sont pas pris en charge.

```powershell
cargo test --manifest-path tools/vir32-audit/Cargo.toml
cargo run --manifest-path tools/vir32-audit/Cargo.toml -- .\export.xml
```

Le programme affiche une ligne par événement pris en charge. `INDICE` signale une correspondance sur le nom de tâche (Security 4698), le nom de fichier `OneDriveUpdaterService.exe` (Sysmon 11) ou le chemin de la valeur Run (Sysmon 13). La comparaison ignore la casse ASCII. `SANS_CORRESPONDANCE` concerne uniquement le champ examiné. Les autres sources sont ignorées. Un export sans événement exploitable ou avec un champ cible manquant provoque une erreur.

## Objectif

Documenter les indices de persistance décrits dans VIR-32 et distinguer les observations confirmées des hypothèses. Les éléments ci-dessous proviennent du ticket. Aucune observation sur la VM ne les confirme à ce stade.

## Indices à examiner

| Technique MITRE ATT&CK | Indice mentionné dans le ticket | Éléments à conserver |
|---|---|---|
| T1053.005 — Tâche planifiée | Tâche nommée `OneDriveUpdaterService` | Nom complet, auteur, état, action déclarée et compte associé |
| T1547.001 — Clés Run | Valeur `OneDriveUpdaterService` dans une clé Run utilisateur | Chemin complet de la clé, utilisateur et donnée de la valeur |

## Sources de preuves

| Source citée dans VIR-32 | Observation recherchée | Limite de l’interprétation |
|---|---|---|
| Windows Security, événement 4698 | Création d’une tâche, compte et nom de tâche | La création seule ne démontre pas son exécution. |
| Sysmon, événement 11 | Création d’un fichier sous `%APPDATA%`, chemin et processus à l’origine de l’écriture | Le chemin seul ne permet pas d’attribuer le fichier à l’implant. |

Comparer les chemins relevés dans chaque source. Le ticket mentionne à la fois la racine de `%APPDATA%` et le sous-dossier `Microsoft\OneDrive`. Conserver les chemins observés tels quels et signaler tout écart.

Un auteur absent ou un nom évoquant OneDrive justifie une vérification. Pour établir une attribution, rapprocher les éléments disponibles sur le même hôte et dans la même fenêtre horaire. Si une source manque, préciser la limite dans le rapport.
