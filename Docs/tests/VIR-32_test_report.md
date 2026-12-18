# VIR-32 — Rapport de tests

**Tests unitaires réussis · Tests VM non exécutés** · [Périmètre et indices](../VIR-32_persistence/README.md)

## Analyseur Rust hors ligne — 18 décembre 2026

Windows x64, Rust et Cargo 1.100.1. Trois tests réussis sur XML fictif, aucun échec. Clippy a terminé sans avertissement avec `--all-targets -- -D warnings`.

| Test | Résultat |
|---|---|
| three_indicators | Trois indices reconnus dans un export groupé |
| near_matches | Trois noms ou chemins proches écartés |
| invalid_or_unsupported | XML incomplet, export vide, fournisseur inconnu seul et champ manquant rejetés |

Ces tests couvrent le traitement des données fictives. La collecte réelle et les observations sur VM restent à vérifier.

## Contexte

| Champ | Valeur |
|---|---|
| VM prévue | `virology-target` |
| Hôte effectivement observé | |
| Référence du snapshot | |
| Branche et commit évalués | |
| Référence Jira ou PR de VIR-29 | |
| Responsable de la collecte | |
| Début, fin et fuseau horaire | |
| Sources disponibles et périodes couvertes | |

## Observations

| Élément demandé dans VIR-32 | Horodatage et source | Résultat observé | Référence de preuve |
|---|---|---|---|
| État de la tâche planifiée | | | |
| Création de tâche dans Security (4698) | | | |
| Création de fichier dans Sysmon (11) | | | |
| Valeur Run éventuelle | | | |
| Délai de reconnexion après redémarrage | | | |
| Délai de reprise après arrêt du processus | | | |

Pour chaque délai, consigner les deux horodatages et leur source. Si les horloges ne sont pas comparables ou si une borne manque, inscrire « indéterminé » et préciser la cause.

## Pièces demandées pour la PR

- [ ] P1 — Capture du Planificateur de tâches avec le nom et l’état de la tâche
- [ ] P2 — Capture horodatée du terminal C2 après redémarrage
- [ ] P3 — Capture de l’événement Security 4698 avec le nom de la tâche

## Conclusion

| Point de revue | Commentaire |
|---|---|
| Faits établis et preuves associées | |
| Écarts et limites de collecte | |
| Décision de revue | En attente |
