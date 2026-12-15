---
title: Dragomand
framed: true
---

**Translate text on your Linux desktop, without sending it anywhere.**
{ .lead }

Dragomand brings offline machine translation to the apps you already
use: your editor, your office suite, your desktop search and a
translator app of its own. It runs Mozilla's translation models, the
ones behind Firefox Translations, on your own computer. Your text
never leaves it, and it works without an internet connection.

![Krakoman translating Bulgarian into English, in tabs.](images/krakoman/krakoman-translate.png){ .screenshot }

**New:** Dragomand 0.3.0 adds Belarusian, Tagalog and Uyghur and
updates models every week. [Read the announcement](news.md).

## Translate where you work

- **[Krakoman](krakoman.md)**, a translator app: translation as you
  type, documents and subtitles, text from images and the screen.
- **Any application**: select text and press a shortcut, or translate
  the clipboard. See [Integrations](integrations.md#selection).
- **[LibreOffice Writer](libreoffice.md)** and
  **[Kate, KWrite and KDevelop](ktexteditor.md)**: translate the
  selection in place, formatting kept.
- **KRunner and GNOME Shell search**: type a phrase, get the
  translation. See [Integrations](integrations.md#krunner).
- **The [Plasma widget](plasma-widget.md)** in your panel, and the
  **[command line](cli.md)** for scripts.

## Why Dragomand

- **Private.** Translation runs on your computer. The network is used
  only to download language models.
- **57 languages.** Every language Mozilla publishes, to and from
  English; Dragomand translates between two other languages through
  English. See the [full list](install.md#available-languages).
- **Good quality.** These are the same models Firefox uses, and they
  keep improving. New and updated models arrive with your normal
  system updates.
- **Light.** It starts when an app needs it, loads each language once
  for all apps, and stops again when you are done.
- **Free software.** GPL-3.0, developed in the open on
  [GitHub](https://github.com/VuteTech/dragomand).

## Get started

Packages are ready for openSUSE, Fedora, Debian, Ubuntu and Arch Linux,
on x86-64 and on 64-bit ARM. Follow the [install page](install.md) for
your distribution, then try it:

```sh
$ dragomanctl translate -f bg -t en "Добро утро. Как си днес?"
Good morning. How are you today?
```

The first time, Dragomand downloads the language model it needs;
after that, everything works offline.

## For developers

Dragomand is a shared service on the D-Bus session bus,
`dev.l10n_bg.dragomand.Translator1`. Any application can translate
short text or whole documents, detect the language and manage models
through it, without bundling an engine or its own copy of the models.
See the [D-Bus API](dbus-api.md) and the
[Qt client library](libdragoman-qt.md).

[Install](install.md) &middot; [Integrations](integrations.md) &middot;
[Documentation](quickstart.md) &middot; [News](news.md)
