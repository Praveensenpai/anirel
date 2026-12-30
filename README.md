<div align="center">

# anirel

**Explore related anime for any MyAnimeList title and spot missing sequels, OVAs, and specials in your library.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/anirel/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/anirel/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/anirel?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/layout-panel-left.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

| Library | Franchise | Missing |
| :---: | :---: | :---: |
| <img src="assets/screenshots/library.svg" alt="Library view" width="280" /> | <img src="assets/screenshots/detail.svg" alt="Franchise view" width="280" /> | <img src="assets/screenshots/missing.svg" alt="Missing entries" width="280" /> |

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/zap.svg?color=%23f9e2af" width="16" height="16" /> | **Loads On Demand** | Opens instantly and fetches related titles only when you ask. |
| <img src="https://api.iconify.design/lucide/calendar.svg?color=%2389b4fa" width="16" height="16" /> | **Release Watch Order** | Sorts every sequel, movie, and special cleanly by air date. |
| <img src="https://api.iconify.design/lucide/search.svg?color=%23a6e3a1" width="16" height="16" /> | **Fuzzy Search** | Matches English, romaji, and Japanese titles even with typos. |
| <img src="https://api.iconify.design/lucide/braces.svg?color=%23cba6f7" width="16" height="16" /> | **Script Friendly** | Supports clean `--json` output across commands. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/anirel/main/install.sh | bash
```

Update anytime:

```bash
anirel update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/anirel.git
cd anirel && cargo install --path .
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
anirel                      # Open the interactive view
anirel related "Yuru Camp"  # List everything related to one title
anirel gaps                 # Show related entries missing from your list
anirel --json gaps          # Machine-readable gap list
```

Keys: `L` load franchise, `/` search, `1`/`2` library or missing, `Enter` open on MyAnimeList, `q` quit.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
