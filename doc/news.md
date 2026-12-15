---
description: "Dragomand release announcements."
---

# News

## Dragomand 0.3.0 {#dragomand-0-3-0}

*15 December 2026*

Dragomand 0.3.0 is out, with new languages, model updates every week and
packages for openSUSE Tumbleweed on 64-bit ARM.

**New languages.** Mozilla published models for Belarusian, Tagalog and
Uyghur, and the missing directions for Albanian (English to Albanian) and
Azerbaijani (Azerbaijani to English). Dragomand now covers 57 languages;
the [install page](install.md#available-languages) lists each one with
its package.

**Weekly model updates.** Language model packages no longer wait for a
Dragomand release. A weekly job checks Mozilla's models and publishes new
or updated packages, so a normal system update brings them in. The
packages are also reproducible.

**Language detection.** Automatic detection now recognizes Uyghur.
Albanian, Basque, Bosnian, Galician, Icelandic and Malay translate
normally but are not detected yet, so give the source language for them
(see the [D-Bus API](dbus-api.md#detectlanguage)).

**Packages.** openSUSE Tumbleweed on 64-bit ARM is now supported through
the `openSUSE_Factory_ARM` repository; see the
[install page](install.md). Packages for 64-bit ARM now cover every
distribution except openSUSE Slowroll and Arch Linux.

**Documentation.** New pages describe the KDE front ends:
[Krakoman](krakoman.md), the
[System Settings module](system-settings.md) and the
[Plasma widget](plasma-widget.md).

**For developers.** Dragomand moved to zbus 6 and needs Rust 1.89 or
newer to build. The D-Bus API is unchanged. Dependency updates fix
several security advisories.

The full release notes are on
[GitHub](https://github.com/VuteTech/dragomand/releases/tag/v0.3.0).
