# VIR-48 — UAC Bypass + Token Elevation

**MITRE :** T1548.002 — Bypass User Account Control | T1134.001 — Token Impersonation/Theft  
**Epic :** VIR-16  
**Priorité :** Haute (Phase 2.5 — prérequis pour credential dump VIR-33)  
**Statut :** 🔴 Non démarré — module `execution/privilege.rs` à créer  
**Deadline :** 15/01/2027  
**Assigné à :** Deniz

---

## Objectif académique et périmètre

Ce ticket implémente l'élévation de privilèges dans le cadre d'un projet pédagogique
supervisé de simulation d'intrusion, **exclusivement dans le lab VirtualBox Host-Only
192.168.56.0/24**, sans accès Internet depuis la cible (Windows 11 Enterprise,
Defender activé). L'objectif est de démontrer comment un implant exécuté en
Medium Integrity peut atteindre le niveau High Integrity (admin) puis SYSTEM,
afin d'éprouver les capacités de détection d'un SOC/EDR.

**Toute utilisation hors de ce lab est hors périmètre et illégale (art. 323-1 Code pénal).**

---

## État actuel du développement

### Structure des sources (branche `feat/VIR-48-privilege-elevation`, 08/12/2026)

```
implant/src/
├── main.rs              ← boucle beacon + validate_evasion() ; mod execution non déclaré
├── communication/
│   ├── mod.rs
│   └── http.rs          ← handshake X25519 + beacon HTTPS (VIR-31, terminé)
├── evasion/
│   ├── mod.rs
│   ├── api_hashing.rs   ← EAT walk FNV-1a (VIR-28, terminé)
│   └── obfuscation.rs   ← macro hide!() — obfstr wrapper (VIR-28, terminé)
├── execution/           ← répertoire vide — VIR-48 non démarré
└── persistence/         ← répertoire vide — VIR-32 non démarré
```

> `execution/` et `persistence/` sont des répertoires vides ajoutés en anticipation.
> Leur absence de contenu **n'est pas une erreur de compilation** : le workspace compile
> proprement en l'état (voir section « Vérifications »). Ce sont des fonctionnalités
> planifiées à implémenter sur la branche `feat/VIR-48-privilege-elevation`.

### Dépendances Win32 déjà déclarées (`implant/Cargo.toml`)

```toml
[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.58", features = [
    "Win32_Foundation",
    "Win32_System_Threading",
    "Win32_System_Registry",
    "Win32_Security",          ← couvre GetTokenInformation, OpenProcessToken,
                                  DuplicateTokenEx, ImpersonateLoggedOnUser
    "Win32_Storage_FileSystem",
    "Win32_System_LibraryLoader",
    ...
] }
```

> `Win32_Security` couvre toutes les API token nécessaires à VIR-48. Aucune feature
> supplémentaire n'est requise pour l'implémentation de base.

---

## Architecture et flux prévus

```
Implant (medium integrity, droits utilisateur)
  │
  ├─ GetTokenInformation(TokenIntegrityLevel)
  │       ↓
  │   Medium → UAC Bypass via fodhelper
  │   (écriture HKCU\...\ms-settings\shell\open\command → spawn fodhelper.exe)
  │       ↓
  │   High integrity (admin sans prompt UAC)
  │
  └─ Si déjà High → Token Impersonation SYSTEM
           │
           OpenProcessToken(SYSTEM process) → DuplicateTokenEx → ImpersonateLoggedOnUser
           ↓
        SYSTEM integrity (accès credential dump, modification registre système)
```

### Fichiers à créer pour VIR-48

```
implant/src/execution/
├── mod.rs             ← pub mod privilege; (et les futurs shell, recon, etc.)
└── privilege.rs       ← get_integrity_level(), uac_bypass_fodhelper(),
                           impersonate_system() — À IMPLÉMENTER
```

`main.rs` devra aussi déclarer `mod execution;` une fois le module créé.

---

## Vérifications effectuées (08/12/2026)

**Environnement :**
- Toolchain : `stable-x86_64-pc-windows-msvc` (Rust stable, Windows natif)
- Target : `x86_64-pc-windows-msvc` (`.cargo/config.toml` : `crt-static`)
- Branche courante : `feat/VIR-48-privilege-elevation`

### `cargo fmt`
```
cargo fmt --workspace
# → Exit 0 — 4 fichiers reformatés (voir diff ci-dessous)
```

Fichiers modifiés (formatage uniquement, aucun impact logique) :
- `c2_server/src/main.rs` — struct littéral multi-ligne, appels enchaînés, bras de `match`
- `commun/src/crypto.rs` — enchaînement `.expand().expect()`
- `implant/src/evasion/api_hashing.rs` — alignement des constantes, ordre des `use`, variables locales
- `implant/src/main.rs` — struct littéral multi-ligne, import `use` multi-lignes, alignement

### `cargo clippy --all-targets`
```
cargo clippy --all-targets --workspace
# → Exit 0 — 2 warnings (voir détail)
```

**Warnings (non bloquants) :**

| # | Fichier | Ligne | Warning |
|---|---------|-------|---------|
| CW-1 | `implant/src/main.rs` | 53 | `clippy::single_match` — `match` externe sur réponse HTTP devrait être `if let` |
| CW-2 | `implant/src/main.rs` | 54 | `clippy::single_match` — `match` interne sur `resp.json()` devrait être `if let` |

Ces deux warnings sont dans le bloc `TODO VIR-29` (placeholder en attente d'implémentation).
Ils seront résolus naturellement lors de l'implémentation de VIR-29 (pipes Win32).

Correction possible dès maintenant :
```
cargo clippy --fix --bin "implant" -p implant --
```

### `cargo check --workspace --target x86_64-pc-windows-msvc`

```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 4m 26s
EXIT:0
```

Exit 0 — 0 erreur, 0 warning. Valide uniquement le socle existant (VIR-28, VIR-31) ;
aucune implémentation VIR-48 n'est présente, ce résultat ne préjuge pas de la compilation
du module `privilege.rs` à créer.

---

## Limites de sécurité et prérequis Windows

| Condition | Impact |
|-----------|--------|
| UAC activé (par défaut Windows 11) | Requis pour observer le comportement de bypass |
| Compte dans le groupe Administrateurs local | Requis pour UAC bypass fodhelper ; échoue pour un compte non-admin |
| Windows 11 avec mises à jour récentes | Technique fodhelper connue ; peut être corrigée par Microsoft |
| PPL activé sur LSASS | Bloque l'accès direct à LSASS ; `ImpersonateLoggedOnUser` SYSTEM ne suffit pas |
| Secure Boot + VBS/HVCI | Durcit l'environnement d'exécution (intégrité du code kernel, isolation VBS) ; n'invalide pas automatiquement les manipulations de token en espace utilisateur |

---

## Mapping MITRE ATT&CK

### T1548.002 — Bypass User Account Control

- **Technique :** Auto-Elevation via fodhelper.exe (technique sans prompt UAC)
- **Mécanisme :** Écriture dans `HKCU\Software\Classes\ms-settings\shell\open\command`
  avant l'exécution de `fodhelper.exe`, qui hérite de ce registre avec auto-élévation
- **Résultat :** Processus fils élevé (High Integrity) sans dialogue UAC
- **Référence :** UACME technique #41

### T1134.001 — Token Impersonation/Theft

- **Technique :** Duplication d'un token SYSTEM depuis un processus privilégié
- **Mécanisme :** `OpenProcessToken` sur un processus SYSTEM (ex. `winlogon.exe`) →
  `DuplicateTokenEx` (TokenImpersonation) → `ImpersonateLoggedOnUser` sur le thread courant
- **Résultat :** Thread courant exécuté avec le contexte de sécurité SYSTEM
- **Prérequis :** SeDebugPrivilege présent dans le token (non garanti même en High Integrity — dépend des droits du compte et de sa configuration) + processus SYSTEM accessible via `OpenProcess`

---

## Dettes techniques existantes (hors scope VIR-48)

Ces points préexistent à VIR-48 et appartiennent à d'autres tickets.

| # | Fichier | Ligne | Description | Ticket |
|---|---------|-------|-------------|--------|
| DT-1 | `c2_server/src/main.rs` | 28 | `_session_key` non stockée — TODO déjà commenté ; bloquant pour chiffrement des commandes | Hors VIR-48 |
| DT-2 | `implant/src/main.rs` | 57 | `let _ = cmd;` — aucune exécution de commande | VIR-29 |
| DT-3 | `communication/http.rs` | 23–26 | `.expect()` sur erreurs réseau — panic si C2 down | À solidifier |
| DT-4 | `communication/http.rs` | 28–30 | `.expect()` sur décodage B64 clé serveur — crash si réponse malformée | À solidifier |
| DT-5 | `c2_server/src/main.rs` | 21–24 | `.expect()` sur décodage B64 client — crash thread serveur si requête malformée | À solidifier |

---

## Prérequis d'intégration futurs (spécifiques à VIR-48)

Ces points devront être résolus **lors de l'implémentation** sur `feat/VIR-48-privilege-elevation` :

| Prérequis | Description |
|-----------|-------------|
| Fermeture des handles Win32 | Chaque `OpenProcessToken`, `DuplicateTokenEx`, `OpenProcess` produit un handle à fermer (`CloseHandle`) — utiliser `std::os::windows::io::OwnedHandle` (stdlib) ou un wrapper RAII maison adapté au type de handle |
| Blocage dans le runtime Tokio | `spawn_blocking` est à réserver aux appels réellement longs ou bloquants, après analyse au cas par cas — `OpenProcess` et `ImpersonateLoggedOnUser` sont en général rapides ; analyser avant d'envelopper systématiquement |
| Type d'erreur unifié | Les API Win32 retourneront des `windows::core::Error` — définir un `ImplantError` ou utiliser `anyhow` pour la cohérence avec le reste de l'implant |
| Test de compilation croisée (optionnel) | Si développement depuis Linux, vérifier avec `cargo xwin build --release --target x86_64-pc-windows-msvc -p implant` — non obligatoire si compilation directe depuis Windows |

---

## Note Blue Team — Comment détecter

### Surveillance du registre — T1548.002 fodhelper

| Clé surveillée | Valeur | Signal |
|----------------|--------|--------|
| `HKCU\Software\Classes\ms-settings\shell\open\command` | Valeur `(Default)` | Création anormale : ne devrait pas exister dans HKCU |
| `HKCU\Software\Classes\ms-settings\shell\open\command` | `DelegateExecute` vide | Indicateur classique de bypass fodhelper |

### Événements Sysmon pertinents

| Event ID Sysmon | Description | Filtre recommandé |
|-----------------|-------------|-------------------|
| **1** (ProcessCreate) | `fodhelper.exe` → fils à High Integrity non attendu | `ParentImage` = `fodhelper.exe` ET `IntegrityLevel` = `High` ET fils non signé |
| **8** (CreateRemoteThread) | Si fallback injection lors du re-spawn élevé | `SourceImage` non-système |
| **10** (ProcessAccess) | Accès à `winlogon.exe`/`lsass.exe` pour duplication de token | `GrantedAccess` élevé (ex. `0x1FFFFF`, `0x1010` selon le scénario — valeurs à adapter au contexte) depuis process non-système |
| **12** (RegistryEvent — Object created) | Création `ms-settings\shell\open\command` dans HKCU | `TargetObject` contient `ms-settings` |
| **13** (RegistryEvent — Value set) | Écriture `(Default)` ou `DelegateExecute` | `TargetObject` contient `ms-settings\shell\open\command` |

### Événements Windows Security

| Event ID | Signal |
|----------|--------|
| **4688** | Création de processus — `CreatorProcessName` = `fodhelper.exe`, `NewProcessName` = chemin de l'implant, `TokenElevationType` = `%%1937` (token élevé dans un contexte UAC ; cette valeur peut aussi apparaître lors d'une élévation légitime — ne prouve pas à elle seule un bypass ; corréler avec `CreatorProcessName` = `fodhelper.exe` et les événements Sysmon 12/13 sur `ms-settings`) |
| **4672** | Privilèges spéciaux assignés à une nouvelle session d'ouverture — `PrivilegeList` contient `SeDebugPrivilege` ; indique que le token dispose du privilège, pas qu'il a été activé par un processus |
| **4703** | Changement de privilège sur un token (`SeDebugPrivilege` activé) |

### Télémétrie ETW

| Provider | GUID | Signal |
|----------|------|--------|
| `Microsoft-Windows-Security-Auditing` | `54849625-5478-4994-A5BA-3E3B0328C30D` | Events 4648, 4672, 4688, 4703 |
| `Microsoft-Windows-Kernel-Registry` | `70EB4F03-C1DE-4F73-A051-33D13D5413BD` | Modifications HKCU non autorisées |
| `Microsoft-Windows-Kernel-Process` | `22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716` | Changements IntegrityLevel |
| `Microsoft-Windows-UAC` | (via Security Auditing) | Élévations silencieuses auto-élevées |

### Règles Sigma

> **Avertissement :** Les règles ci-dessous sont des exemples de détection **non validées par
> un compilateur Sigma**. Elles sont à considérer comme `experimental` uniquement et doivent
> être testées et adaptées avant tout déploiement en production.

#### T1548.002 — Écriture registre ms-settings (règle indépendante 1/2)

```yaml
# Non validée par un compilateur Sigma — experimental uniquement
title: Suspicious ms-settings Registry Key Creation in HKCU
id: b2f8a4c3-1e7d-4a9f-82b0-5c3d6e8f1a2b
status: experimental
description: |
  Détecte la création ou modification de HKCU\Software\Classes\ms-settings\shell\open\command
  — clé qui ne devrait jamais exister dans HKCU en conditions normales.
references:
  - https://attack.mitre.org/techniques/T1548/002/
  - https://github.com/hfiref0x/UACME (technique #41)
logsource:
  product: windows
  service: sysmon
detection:
  selection:
    EventID:
      - 12
      - 13
    TargetObject|contains: '\ms-settings\shell\open\command'
  condition: selection
falsepositives:
  - Aucun attendu — cette clé ne devrait pas exister dans HKCU
level: high
tags:
  - attack.privilege_escalation
  - attack.t1548.002
```

#### T1548.002 — Exécution fodhelper depuis processus utilisateur (règle indépendante 2/2)

```yaml
# Non validée par un compilateur Sigma — experimental uniquement
title: fodhelper.exe Spawned with High Integrity from User Process
id: c7a3b5d1-2e8f-4c0a-9b6d-1f3e7a4c8b2e
status: experimental
description: |
  Détecte un processus fils lancé par fodhelper.exe avec un niveau d'intégrité High.
  La corrélation temporelle avec la règle b2f8a4c3 (écriture registre) relève du SIEM.
references:
  - https://attack.mitre.org/techniques/T1548/002/
logsource:
  product: windows
  service: sysmon
detection:
  selection:
    EventID: 1
    ParentImage|endswith: '\fodhelper.exe'
    IntegrityLevel: 'High'
  filter_legit:
    Image|startswith:
      - 'C:\Windows\System32\'
      - 'C:\Windows\SysWOW64\'
  condition: selection and not filter_legit
falsepositives:
  - fodhelper.exe lançant des processus système légitimes (filtré)
level: high
tags:
  - attack.privilege_escalation
  - attack.t1548.002
```

#### T1134.001 — SYSTEM Token Impersonation

```yaml
# Non validée par un compilateur Sigma — experimental uniquement
title: SYSTEM Token Impersonation from Non-System Process
id: d4e2b7f9-3c1a-4b8e-91d0-6f7a2c5e8b3d
status: experimental
description: |
  Détecte l'accès à un processus SYSTEM (winlogon, lsass) pour duplication de token
  depuis un processus non-système avec GrantedAccess élevé.
references:
  - https://attack.mitre.org/techniques/T1134/001/
logsource:
  product: windows
  service: sysmon
detection:
  selection:
    EventID: 10
    TargetImage|endswith:
      - '\winlogon.exe'
      - '\lsass.exe'
      - '\services.exe'
    GrantedAccess:
      - '0x1fffff'
      - '0x1010'
  filter_legit:
    SourceImage|startswith:
      - 'C:\Windows\System32\'
      - 'C:\Program Files\'
  condition: selection and not filter_legit
falsepositives:
  - Outils de sécurité légitimes (CrowdStrike, SentinelOne)
  - Debuggers (WinDbg, x64dbg)
level: high
tags:
  - attack.privilege_escalation
  - attack.t1134.001
```

#### SeDebugPrivilege assigné à un compte non-service

```yaml
# Non validée par un compilateur Sigma — experimental uniquement
title: SeDebugPrivilege Assigned to Non-System Account
id: a1c3f5e7-9b2d-4e6f-83a1-7d4b8c2e5f9a
status: experimental
description: |
  SeDebugPrivilege présent dans le token d'une nouvelle session non-SYSTEM.
  L'événement 4672 est généré à l'ouverture de session, pas lors de l'activation
  du privilège par un processus.
logsource:
  product: windows
  service: security
detection:
  selection:
    EventID: 4672
    PrivilegeList|contains: 'SeDebugPrivilege'
  filter_legit:
    SubjectLogonId: '0x3e7'   # SYSTEM (S-1-5-18)
  condition: selection and not filter_legit
falsepositives:
  - Membres du groupe Administrateurs (normal à l'ouverture de session interactive)
level: medium
tags:
  - attack.privilege_escalation
  - attack.t1134.001
```

---

## Recommandations de prévention et de détection

| Mesure | Description | Impact sur VIR-48 |
|--------|-------------|-------------------|
| **UAC niveau "Always Notify"** | Par défaut Windows 11 est en "Notify changes" — passage à Always Notify bloque auto-elevation | Bloque le vecteur fodhelper |
| **Windows Defender Credential Guard** | Protège les identifiants en mémoire LSASS dans un VSM isolé — réduit le risque de credential theft mais ne bloque pas directement l'impersonation de token SYSTEM (T1134.001) | Réduit la surface, ne bloque pas T1134.001 |
| **WDAC (Application Control)** | Bloque l'exécution de binaires non signés | Empêche le re-spawn de l'implant élevé |
| **Sysmon config (SwiftOnSecurity)** | Events 1, 10, 12, 13 activés | Haute — couvre les deux techniques |
| **Audit Policy Process Creation (4688)** | GPO | Moyenne — génère du volume |
| **Microsoft Defender for Endpoint (MDE)** | Détection comportementale possible via la télémétrie MDE ; aucune règle ASR ne couvre spécifiquement fodhelper — la détection dépend des règles comportementales configurées | Possible, sans garantie |

---

## Points nécessitant une revue humaine

| Point | Raison |
|-------|--------|
| **Processus SYSTEM cible** pour `ImpersonateLoggedOnUser` | `winlogon.exe` recommandé plutôt que `lsass.exe` (PPL) — validation technique de l'équipe dans le lab |
| **Nettoyage de la clé registre après bypass** | La clé `ms-settings\shell\open\command` doit être supprimée après le bypass — ce cleanup est **inclus dans le scope VIR-48** |
| **Persistance du token élevé dans Tokio** | L'impersonation est thread-local — les threads du runtime ne seront pas tous élevés ; confirmer l'architecture avec l'équipe |
| **Tests unitaires** | La détection du niveau d'intégrité peut être mockée (`GetTokenInformation`) ; le bypass en lui-même ne peut être testé que sur la VM |
