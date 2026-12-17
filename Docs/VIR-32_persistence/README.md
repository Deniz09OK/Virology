# VIR-32 — Persistance Windows

**Brouillon Blue Team** · Validation en attente de VIR-29 · [Rapport de tests](../tests/VIR-32_test_report.md)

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
