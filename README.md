<h1 align="center">Jilog</h1>

<p align="center">
  <strong>Le temps logué face aux story points, sprint par sprint.</strong><br />
  Une app desktop pour les personnes qui organisent les sprints sur Jira Cloud.
</p>

<p align="center">
  <img src="docs/apercu-clair.png" alt="Tableau de bord Jilog : heures par story point, heures par personne, évolution entre sprints" width="900" />
</p>

<p align="center"><sub>Captures réalisées avec des données de démonstration.</sub></p>

---

## Pourquoi

Jira montre bien les story points et laisse loguer du temps sur chaque ticket. En revanche, il ne donne pas de **vue d'ensemble** : combien d'heures chaque personne a passées sur le sprint, et ce que ça représente par rapport aux points estimés.

Jilog additionne les worklogs et les story points d'un ou plusieurs sprints. Il les présente par personne, par sprint et par ticket, et signale les écarts.

## Ce que montre l'app

| | |
|---|---|
| **Heures par story point** | Le chiffre clé : combien d'heures coûte un point dans ton équipe. |
| **Par personne** | Heures loguées, points assignés et ratio heures/point de chacun, placé face à la moyenne de l'équipe. Un clic sur une personne filtre tout le tableau de bord. |
| **D'un sprint à l'autre** | Heures, points terminés sur points engagés, et heures par point, sprint par sprint. |
| **Tickets** | Table triable avec recherche, et des signaux sur les écarts : **Dépassement** (plus de 2× la médiane d'heures par point), **Pas de temps** (estimé mais rien de logué), **Pas estimé** (du temps logué sans points). |

### Règles de calcul

- Le temps est attribué à **l'auteur du worklog**, pas à la personne assignée.
- Le temps des **sous-tâches** est compté dans leur story.
- Un ticket **reporté** sur plusieurs sprints n'est compté qu'une fois. Son temps est réparti selon la date de chaque worklog.
- Une option permet de ne compter que le temps logué **pendant les dates du sprint**.
- Le champ story points est **détecté automatiquement** (« Story point estimate » en team-managed, « Story Points » en company-managed).

<p align="center">
  <img src="docs/apercu-sombre.png" alt="Jilog en thème sombre" width="900" />
</p>

## Installation

### Depuis le paquet (Fedora / RHEL)

```bash
npm install
npm run tauri build -- --bundles rpm
sudo dnf install src-tauri/target/release/bundle/rpm/Jilog-*.rpm
```

Jilog apparaît ensuite dans le menu des applications. Pour un `.deb` ou un `.AppImage`, remplace `rpm` par `deb` ou `appimage`.

### Prérequis de build

- [Rust](https://rustup.rs) et Node.js 20+
- Sous Fedora : `sudo dnf install webkit2gtk4.1-devel openssl-devel libappindicator-gtk3-devel librsvg2-devel`
- Pour les autres systèmes, voir les [prérequis Tauri](https://v2.tauri.app/start/prerequisites/)

## Premier lancement

1. Crée un token d'API sur [id.atlassian.com](https://id.atlassian.com/manage-profile/security/api-tokens).
2. Dans Jilog, saisis l'adresse de ton Jira (`mon-equipe.atlassian.net`), ton e-mail et le token.
3. Choisis un board, coche un ou plusieurs sprints : c'est prêt.

**Le token est rangé dans le trousseau du système** (GNOME Keyring / KWallet via Secret Service), jamais dans un fichier. Il ne quitte pas la partie Rust de l'app : l'interface ne le voit jamais. Jilog ne fait que **lire** dans Jira.

## Développement

```bash
npm install
npm run tauri dev          # app en mode dev, rechargement à chaud
npm run check              # vérification TypeScript / Svelte
cd src-tauri && cargo test # tests des règles de calcul
```

Tester la connexion à ton Jira, avec les identifiants enregistrés dans le trousseau :

```bash
cd src-tauri && cargo test -- --ignored --nocapture
```

### Architecture

```
src-tauri/src/
  jira.rs        client Jira Cloud : pagination, worklogs, détection du champ story points
  aggregate.rs   calculs purs (sprints + tickets + worklogs → tableau de bord), testés
  lib.rs         commandes Tauri, trousseau, cache mémoire
src/
  routes/+page.svelte    écran principal : sélection, chiffres clés
  lib/People.svelte      vue par personne
  lib/Trend.svelte       évolution entre sprints
  lib/Issues.svelte      table des tickets
  lib/BoardPicker.svelte sélecteur de board
  lib/Setup.svelte       connexion à Jira
```

**Stack :** [Tauri 2](https://v2.tauri.app) · Rust (`reqwest`, `keyring`) · [Svelte 5](https://svelte.dev) · aucune lib de graphiques, les visualisations sont en CSS. L'app pèse environ 4 Mo et utilise la webview du système, sans Chromium embarqué.

## Limites connues

- Jira Cloud uniquement (pas Server / Data Center).
- Pas d'historique stocké : les données sont relues depuis Jira à chaque session. Le bouton **Rafraîchir** vide le cache.
- Les boards kanban sont ignorés, puisqu'ils n'ont pas de sprints.
