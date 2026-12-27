<div align="center">

**Live demo → https://waiting-game-site.vercel.app**

# 🦖 Waiting Game

**A transparent overlay game that lives on your desktop — play while you wait.**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Contributor Covenant](https://img.shields.io/badge/Contributor%20Covenant-2.1-4baaaa.svg)](CODE_OF_CONDUCT.md)
[![Release](https://img.shields.io/github/v/release/ziuus/waiting-game?color=%23ff4b2b)](https://github.com/ziuus/waiting-game/releases/latest)
[![Platform](https://img.shields.io/badge/platform-linux%20%7C%20windows%20%7C%20macos-blue)](https://github.com/ziuus/waiting-game/releases)

<br />

<img src="exports/demo_workflow.gif" width="100%" alt="Waiting Game - Demo Workflow" />

<br />

</div>

Waiting Game is a full-screen transparent overlay that sits quietly on your desktop until summoned. Six game modes, global leaderboards, and near-zero resource cost when idle. Built with **Tauri v2** and **Rust** — runs natively on Linux, Windows, and macOS.

> Building this in the open — if it saves you time, a star helps others find it.
> Found a bug, or have an idea? [Open an issue](https://github.com/ziuus/waiting-game/issues).
> Cross-platform bug reports (Windows/macOS/Linux) help most.

---

## Gallery

<details>
<summary><b>🦖 Dino Runner</b> — Classic runner with jump physics</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-57-49.png" width="49%" alt="Dino Runner gameplay" />
  <img src="Pictures/Screenshot_2026-07-05_10-58-09.png" width="49%" alt="Dino Runner with score" />
  <br />
  <img src="Pictures/Screenshot_2026-07-05_10-57-05.png" width="49%" alt="Dino Runner game over" />
  <img src="Pictures/Screenshot_2026-07-05_10-57-55.png" width="49%" alt="Dino Runner obstacle view" />
</div>
</details>

<details>
<summary><b>🐦 Flappy Bird</b> — Momentum-based flight with neon pipes</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-53-36.png" width="49%" alt="Flappy Bird gameplay" />
  <img src="Pictures/Screenshot_2026-07-05_10-53-53.png" width="49%" alt="Flappy Bird in action" />
  <br />
  <img src="Pictures/Screenshot_2026-07-05_10-53-57.png" width="49%" alt="Flappy Bird flythrough" />
</div>
</details>

<details>
<summary><b>🌀 Gravity Runner</b> — Gravity-flip runner with spikes</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-54-09.png" width="49%" alt="Gravity Runner gameplay" />
  <img src="Pictures/Screenshot_2026-07-05_10-54-26.png" width="49%" alt="Gravity Runner action" />
</div>
</details>

<details>
<summary><b>🛡️ Defender</b> — Side-scrolling space shooter</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-54-43.png" width="49%" alt="Defender gameplay" />
  <img src="Pictures/Screenshot_2026-07-05_10-58-17.png" width="49%" alt="Defender action" />
  <br />
  <img src="Pictures/Screenshot_2026-07-05_10-58-22.png" width="49%" alt="Defender in game" />
</div>
</details>

<details>
<summary><b>🐍 Cyber Snake</b> — Grid-based snake with glowing food</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-56-00.png" width="49%" alt="Cyber Snake gameplay" />
  <img src="Pictures/Screenshot_2026-07-05_10-58-00.png" width="49%" alt="Cyber Snake in action" />
</div>
</details>

<details>
<summary><b>🧱 Neon Breakout</b> — Paddle-and-ball breakout with brick waves</summary>
<br />
<div align="center">
  <img src="Pictures/Screenshot_2026-07-05_10-58-39.png" width="49%" alt="Neon Breakout gameplay" />
</div>
</details>

---

## Features

- **Transparent overlay** — Full-screen, no window chrome, doesn't block your desktop.
- **Always-on-top** — Available with a keypress, never lost behind other windows.
- **Six game modes** — Dino Runner, Flappy Bird, Gravity Runner, Cyber Snake, Neon Breakout, and Defender.
- **Global leaderboards** — Submit scores to a live leaderboard and track your rank across all players.
- **Dynamic difficulty** — Easy, Normal, and Hard presets with per-game speed, physics, and spacing.
- **Customizable roster** — Enable, disable, rename, and theme games through the config file.
- **Near-zero idle cost** — No CPU or RAM draw when the game isn't running.

## Installation

### Linux (x86-64)

Download the v0.4.2 AppImage into the current directory and launch it:

```bash
curl -fL -o ./waiting-game.AppImage \
  https://github.com/ziuus/waiting-game/releases/download/v0.4.2/waiting-game_0.4.2_amd64.AppImage &&
  chmod +x ./waiting-game.AppImage &&
  ./waiting-game.AppImage
```

[See other installation methods below.](#more-installation-options)

#### Hyprland launcher

If you add a launch keybind, use the AppImage’s absolute path. Run `realpath ./waiting-game.AppImage` from the directory where you downloaded it. This is a launcher, not a window toggle.

The separate source installer uses its own wrapper for [Hyprland integration](waiting-game.conf). Keep the original checkout in place if you use that installer.

### macOS (Apple Silicon)

Download `waiting-game_0.4.2_aarch64.dmg` from [the v0.4.2 release](https://github.com/ziuus/waiting-game/releases/tag/v0.4.2). This release does not include an Intel Mac installer.

### Windows (x64)

Download the `.exe` or `.msi` installer from [the v0.4.2 release](https://github.com/ziuus/waiting-game/releases/tag/v0.4.2).

### More Installation Options

<details>
<summary>Package Manager Manifests</summary>

| OS       | Method    | Status  | Manifest                                        |
| :------- | :-------- | :------ | :---------------------------------------------- |
| Arch     | AUR       | Planned | `waiting-game-bin`                              |
| Windows  | WinGet    | Draft   | `packaging/winget/waiting-game.installer.yaml`  |
| macOS    | Homebrew  | Draft   | `packaging/homebrew/waiting-game.rb`            |
| Universal | npm      | Planned | `npx waiting-game`                              |

> Manifests exist in `packaging/` but are not published to public registries yet.
</details>

---

## Configuration

The game reads `~/.config/waiting-game/config.json` (auto-created with defaults if missing).

```json
{
  "activeGame": "dino",
  "activeDifficulty": "normal",
  "games": {
    "dino": { "enabled": true, "displayName": "Dino Runner" },
    "flappy": { "enabled": true, "displayName": "Flappy Bird" },
    "gravity": { "enabled": true, "displayName": "Gravity Runner" },
    "snake": { "enabled": true, "displayName": "Cyber Snake" },
    "breakout": { "enabled": true, "displayName": "Neon Breakout" },
    "defender": { "enabled": true, "displayName": "Defender" }
  },
  "themes": { /* per-game player, obstacle, and score colors */ },
  "difficultyModes": { /* fine-tune easy/normal/hard physics */ }
}
```

## Usage

Run the binary. The game window appears full-screen and transparent.

| Key          | Action                       |
| :----------- | :--------------------------- |
| `SPACE`      | Jump / Initialize            |
| `H`          | Hide the game window         |
| `Tab`        | Cycle controls on game-over screen |

For a custom Linux launcher, use the actual executable path. The [Hyprland launch instructions](#hyprland-launcher) distinguish an AppImage launch from the source installer’s toggle.

---

## Game Modes

| Mode              | Description                                              |
| :---------------- | :------------------------------------------------------- |
| **Dino Runner**   | Classic runner with jump physics. Dodge cacti and birds. |
| **Flappy Bird**   | Momentum-based flight through neon pipe gaps.            |
| **Gravity Runner** | Gravity-flip runner. Navigate spikes by reversing gravity. |
| **Cyber Snake**    | Grid-based snake. Collect glowing food, avoid walls.     |
| **Neon Breakout**  | Paddle-and-ball breakout. Clear brick waves for score.   |
| **Defender**       | Side-scrolling space shooter. Destroy enemies, protect shields. |

## Tech Stack

- **Core:** Rust, Tauri v2
- **Frontend:** Vanilla JS / Canvas API
- **Leaderboard:** Firebase Firestore

---

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and contribution guidelines.

<p align="center">
  <sub>Built with ❤️ by <a href="https://github.com/ziuus">Noel Paul Tomy</a></sub>
  <br />
  <sub>MIT &mdash; see <a href="LICENSE">LICENSE</a></sub>
</p>