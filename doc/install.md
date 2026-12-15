# Installation

Dragomand works on any Linux desktop: openSUSE, Fedora, Debian, Ubuntu
and Arch Linux, on ordinary PCs (x86-64) and 64-bit ARM. Pick your
system and what you want below, and the commands update to match.
Paste them into a terminal, and that is all: there is nothing to
configure or enable afterwards.

## Install from packages {#from-a-distribution-package}

<div class="installer">
<p class="installer-step">1. Your system</p>
<div class="installer-choices" role="radiogroup" aria-label="1. Your system">
<input type="radio" name="installer-os" id="os-tw" checked><label for="os-tw">openSUSE Tumbleweed</label>
<input type="radio" name="installer-os" id="os-twarm"><label for="os-twarm">openSUSE Tumbleweed (ARM)</label>
<input type="radio" name="installer-os" id="os-slowroll"><label for="os-slowroll">openSUSE Slowroll</label>
<input type="radio" name="installer-os" id="os-leap"><label for="os-leap">openSUSE Leap 16.0</label>
<input type="radio" name="installer-os" id="os-fedora"><label for="os-fedora">Fedora 44</label>
<input type="radio" name="installer-os" id="os-deb13"><label for="os-deb13">Debian 13</label>
<input type="radio" name="installer-os" id="os-debtesting"><label for="os-debtesting">Debian testing</label>
<input type="radio" name="installer-os" id="os-debunstable"><label for="os-debunstable">Debian unstable</label>
<input type="radio" name="installer-os" id="os-ubuntu"><label for="os-ubuntu">Ubuntu 26.04</label>
<input type="radio" name="installer-os" id="os-arch"><label for="os-arch">Arch Linux</label>
</div>
<p class="installer-step">2. What to install</p>
<div class="installer-choices installer-packages">
<span class="installer-fixed">Dragomand (always)</span>
<input type="checkbox" id="pk-krakoman"><label for="pk-krakoman">Krakoman, the translator app</label>
<input type="checkbox" id="pk-plasmoid"><label for="pk-plasmoid">Plasma panel widget</label>
<input type="checkbox" id="pk-kcm"><label for="pk-kcm">KDE System Settings page</label>
<input type="checkbox" id="pk-kte"><label for="pk-kte">Kate, KWrite and KDevelop plugin</label>
<input type="checkbox" id="pk-models"><label for="pk-models">All languages offline (about 3 GB)</label>
</div>
<p class="installer-step">3. Copy these commands into a terminal</p>
<pre class="installer-commands"><code><span class="d d-tw">sudo zypper addrepo https://download.opensuse.org/repositories/home:/blago:/dragomand/openSUSE_Tumbleweed/home:blago:dragomand.repo
sudo zypper refresh
</span><span class="d d-twarm">sudo zypper addrepo https://download.opensuse.org/repositories/home:/blago:/dragomand/openSUSE_Factory_ARM/home:blago:dragomand.repo
sudo zypper refresh
</span><span class="d d-slowroll">sudo zypper addrepo https://download.opensuse.org/repositories/home:/blago:/dragomand/openSUSE_Slowroll/home:blago:dragomand.repo
sudo zypper refresh
</span><span class="d d-leap">sudo zypper addrepo https://download.opensuse.org/repositories/home:/blago:/dragomand/16.0/home:blago:dragomand.repo
sudo zypper refresh
</span><span class="d d-fedora">sudo dnf config-manager addrepo --from-repofile=https://download.opensuse.org/repositories/home:/blago:/dragomand/Fedora_44/home:blago:dragomand.repo
</span><span class="d d-deb13">curl -fsSL https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_13/Release.key \
  | sudo tee /etc/apt/keyrings/dragomand.asc &gt; /dev/null
echo 'deb [signed-by=/etc/apt/keyrings/dragomand.asc] https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_13/ /' \
  | sudo tee /etc/apt/sources.list.d/dragomand.list
sudo apt update
</span><span class="d d-debtesting">curl -fsSL https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_Testing/Release.key \
  | sudo tee /etc/apt/keyrings/dragomand.asc &gt; /dev/null
echo 'deb [signed-by=/etc/apt/keyrings/dragomand.asc] https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_Testing/ /' \
  | sudo tee /etc/apt/sources.list.d/dragomand.list
sudo apt update
</span><span class="d d-debunstable">curl -fsSL https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_Unstable/Release.key \
  | sudo tee /etc/apt/keyrings/dragomand.asc &gt; /dev/null
echo 'deb [signed-by=/etc/apt/keyrings/dragomand.asc] https://download.opensuse.org/repositories/home:/blago:/dragomand/Debian_Unstable/ /' \
  | sudo tee /etc/apt/sources.list.d/dragomand.list
sudo apt update
</span><span class="d d-ubuntu">curl -fsSL https://download.opensuse.org/repositories/home:/blago:/dragomand/xUbuntu_26.04/Release.key \
  | sudo tee /etc/apt/keyrings/dragomand.asc &gt; /dev/null
echo 'deb [signed-by=/etc/apt/keyrings/dragomand.asc] https://download.opensuse.org/repositories/home:/blago:/dragomand/xUbuntu_26.04/ /' \
  | sudo tee /etc/apt/sources.list.d/dragomand.list
sudo apt update
</span><span class="d d-arch">key=$(curl -fsSL https://download.opensuse.org/repositories/home:/blago:/dragomand/Arch/x86_64/home_blago_dragomand_Arch.key)
fingerprint=$(gpg --quiet --with-colons --import-options show-only --import --fingerprint &lt;&lt;&lt; "$key" \
  | awk -F: '$1 == "fpr" { print $10; exit }')
sudo pacman-key --add - &lt;&lt;&lt; "$key"
sudo pacman-key --lsign-key "$fingerprint"
printf '\n[home_blago_dragomand_Arch]\nServer = https://download.opensuse.org/repositories/home:/blago:/dragomand/Arch/$arch\n' \
  | sudo tee -a /etc/pacman.conf
</span><span class="f f-zypper">sudo zypper install</span><span class="f f-dnf">sudo dnf install</span><span class="f f-apt">sudo apt install</span><span class="f f-pacman">sudo pacman -Syu</span> dragomand<span class="c c-krakoman"> krakoman</span><span class="c c-plasmoid"> dragoman-plasmoid</span><span class="c c-kcm"> dragoman-kcm</span><span class="c c-kte"> dragoman-ktexteditor</span><span class="c c-models"> dragomand-models-all</span></code></pre>
<p class="f f-zypper installer-note"><code>zypper refresh</code> asks whether to trust the repository key; answer <code>a</code> to trust it always.</p>
<p class="f f-dnf installer-note"><code>dnf</code> shows the repository key's fingerprint on first use and asks you to confirm it.</p>
<p class="f f-apt installer-note">If <code>curl</code> is missing, install it first with <code>sudo apt install curl</code>.</p>
<p class="f f-pacman installer-note">The <code>$arch</code> in the <code>Server</code> line is literal: pacman fills it in.</p>
<p class="d d-twarm installer-note">This is the repository for Tumbleweed on 64-bit ARM (aarch64).</p>
</div>

The first command adds the Dragomand repository; after that, new
versions and new language models arrive with your normal system
updates. The repository is signed, and the commands import its key.
To add an application later, run only the last command with its
package name.

### What you can install {#desktop-applications}

| Choice | Package | What it gives you |
|---|---|---|
| Dragomand | `dragomand` | The translation service, the `dragomanctl` command and the KRunner and GNOME Shell search providers. Every other package needs it. |
| Krakoman | `krakoman` | [Krakoman](krakoman.md), a translator app: translation as you type, documents, subtitles and text from images. |
| Plasma panel widget | `dragoman-plasmoid` | The [Plasma widget](plasma-widget.md): a small translator in your panel. |
| KDE System Settings page | `dragoman-kcm` | The [System Settings module](system-settings.md): memory, network and installed languages. |
| Kate, KWrite and KDevelop plugin | `dragoman-ktexteditor` | The [KTextEditor plugin](ktexteditor.md): translate the selection in the editor. |
| All languages offline | `dragomand-models-all` | Every language model, for machines without internet. See [Language models](#language-models). |

The [LibreOffice extension](libreoffice.md) is not a package: it
installs from LibreOffice's Extension Manager. Other ways to use
Dragomand, such as a keyboard shortcut for any application, are on
the [Integrations](integrations.md) page.

## Try it {#nothing-to-enable}

```sh
dragomanctl translate -f bg -t en "Добро утро. Как си днес?"
```

The first translation for a language downloads its model from
Mozilla, about 40 MB, and checks it. After that everything works
offline. The [Quick start](quickstart.md) shows more.

There is no service to enable or start. Dragomand starts by itself when
an application needs it and stops again after a short idle period.
`systemctl --user status dragomand.service` shows it only while it is
running.

Models update with your system packages, or when you run
`dragomanctl update`. To check for model updates weekly, enable the
timer:

```sh
systemctl --user enable --now dragomand-update.timer
```

## Language models {#language-models}

The `dragomand` package holds no models: by default each language pair
downloads from Mozilla the first time you use it, into your home
directory. For machines without network access, or to skip that first
download, install model packages instead. There is one per language,
named `dragomand-model-` plus the language code, holding every direction
between that language and English: `dragomand-model-bg`,
`dragomand-model-de`, `dragomand-model-zh-hans` and so on. Translating
between two non-English languages works through English when both are
installed. Packaged models live in the read-only system store
`/usr/share/dragomand/models` and update with your system.

To install every language at once, install `dragomand-models-all`, a
meta package that depends on all of them (roughly 3 GB), or tick "All languages" above.

### Available languages {#available-languages}

Mozilla publishes models for 57 languages, each in both directions with
English. The model packages, as of December 2026:

| Language | Package |
|---|---|
| Afrikaans | `dragomand-model-af` |
| Albanian | `dragomand-model-sq` |
| Arabic | `dragomand-model-ar` |
| Azerbaijani | `dragomand-model-az` |
| Basque | `dragomand-model-eu` |
| Belarusian | `dragomand-model-be` |
| Bengali | `dragomand-model-bn` |
| Bosnian | `dragomand-model-bs` |
| Bulgarian | `dragomand-model-bg` |
| Catalan | `dragomand-model-ca` |
| Chinese (Simplified) | `dragomand-model-zh-hans` |
| Chinese (Traditional) | `dragomand-model-zh-hant` |
| Croatian | `dragomand-model-hr` |
| Czech | `dragomand-model-cs` |
| Danish | `dragomand-model-da` |
| Dutch | `dragomand-model-nl` |
| Estonian | `dragomand-model-et` |
| Finnish | `dragomand-model-fi` |
| French | `dragomand-model-fr` |
| Galician | `dragomand-model-gl` |
| German | `dragomand-model-de` |
| Greek | `dragomand-model-el` |
| Gujarati | `dragomand-model-gu` |
| Hebrew | `dragomand-model-he` |
| Hindi | `dragomand-model-hi` |
| Hungarian | `dragomand-model-hu` |
| Icelandic | `dragomand-model-is` |
| Indonesian | `dragomand-model-id` |
| Italian | `dragomand-model-it` |
| Japanese | `dragomand-model-ja` |
| Kannada | `dragomand-model-kn` |
| Korean | `dragomand-model-ko` |
| Latvian | `dragomand-model-lv` |
| Lithuanian | `dragomand-model-lt` |
| Malay | `dragomand-model-ms` |
| Malayalam | `dragomand-model-ml` |
| Marathi | `dragomand-model-mr` |
| Norwegian Bokmål | `dragomand-model-nb` |
| Persian | `dragomand-model-fa` |
| Polish | `dragomand-model-pl` |
| Portuguese | `dragomand-model-pt` |
| Romanian | `dragomand-model-ro` |
| Russian | `dragomand-model-ru` |
| Serbian | `dragomand-model-sr` |
| Slovak | `dragomand-model-sk` |
| Slovenian | `dragomand-model-sl` |
| Spanish | `dragomand-model-es` |
| Swedish | `dragomand-model-sv` |
| Tagalog | `dragomand-model-tl` |
| Tamil | `dragomand-model-ta` |
| Telugu | `dragomand-model-te` |
| Thai | `dragomand-model-th` |
| Turkish | `dragomand-model-tr` |
| Ukrainian | `dragomand-model-uk` |
| Urdu | `dragomand-model-ur` |
| Uyghur | `dragomand-model-ug` |
| Vietnamese | `dragomand-model-vi` |

Belarusian, Tagalog and Uyghur are new in December 2026, and Albanian
and Azerbaijani gained their missing direction (English to Albanian,
Azerbaijani to English). New languages appear here and in the
repositories as Mozilla releases them; `dragomanctl pairs` lists what
your installation can download right now.

## Requirements {#requirements}

- Linux with a D-Bus session bus (any modern desktop session has one).
- x86-64 or 64-bit ARM. Distribution packages target the x86-64-v2
  baseline; the engine's int8 hot path detects AVX2 and AVX-512 at runtime,
  so packages stay fast on capable machines.
- Roughly 40 MB of disk per installed language pair.
- Roughly 260 MiB of memory per actively loaded pair. The default memory
  budget is 512 MiB, enough for two warm pairs.

Packages are built on the
[openSUSE Build Service](https://build.opensuse.org/package/show/home:blago:dragomand/dragomand),
for 64-bit ARM on every distribution but openSUSE Slowroll and Arch
Linux.

## From source

The source lives at
[github.com/VuteTech/dragomand](https://github.com/VuteTech/dragomand).
The build has two stages: the C++ engine first, then the Rust workspace.

```sh
git clone https://github.com/VuteTech/dragomand.git
cd dragomand

# 1. The engine (slow the first time; ccache helps on rebuilds)
cmake -S engine -B engine/build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build engine/build -j 4

# 2. The daemon and the client
export DRAGOMAN_ENGINE_LIB_DIR=$PWD/engine/build
cargo build --release --locked --workspace
```

Notes:

- The Rust workspace needs Rust 1.89 or newer.
- The release tarball contains the pinned Mozilla engine sources in
  `engine/vendor/`, so no network access is needed to build.
- The build resolves the CBLAS interface through pkg-config (`cblas`,
  `openblas`, `flexiblas`, in that order) and refuses to configure when
  none is found. Intel MKL is never used.
- For a distributable binary add `-DBUILD_ARCH=x86-64-v2` to the CMake
  configure step.
- `cargo test --workspace` runs the test suite; the daemon tests need
  `dbus-daemon` installed and run on a private bus.
- A plain `cargo build` reports the development version `0.0.0-dev`;
  release versions come from the git tag and are stamped into the release
  tarball.
- To build the Arch package from a checkout instead of using the
  repository, see the comment at the top of `packaging/obs/PKGBUILD`.

## Models for offline machines

Besides the model packages above, you can copy a filled user store
from another machine, or build your own model package that installs
into the read-only system store:

```sh
dragomanctl store install --root "$pkgdir/usr/share/dragomand/models" bg-en en-bg
```

`packaging/examples/dragomand-model-bg-en/PKGBUILD` is a complete example. See
[Managing models](models.md) for how the stores fit together.

## Package contents

On Debian and Ubuntu the BLAS implementation is chosen through the
`libblas.so.3` alternatives system; on Fedora, FlexiBLAS is picked up
directly. OpenBLAS is the recommended implementation everywhere.

A package installs:

| File | Path |
|---|---|
| Daemon (not in `PATH`) | `/usr/lib/dragomand/dragomand` |
| Command line client | `/usr/bin/dragomanctl` |
| systemd user unit | `/usr/lib/systemd/user/dragomand.service` |
| Update timer (opt-in) | `/usr/lib/systemd/user/dragomand-update.{service,timer}` |
| D-Bus activation | `/usr/share/dbus-1/services/dev.l10n_bg.dragomand.Translator1.service` |
| D-Bus interface description | `/usr/share/dbus-1/interfaces/dev.l10n_bg.dragomand.Translator1.xml` |
| Icon | `/usr/share/icons/hicolor/scalable/apps/dev.l10n_bg.dragomand.svg` |
| Licenses | `/usr/share/licenses/dragomand/` |
