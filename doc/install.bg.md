---
title: Инсталиране
---

# Инсталиране

Dragomand работи на всяка работна среда в Линукс: openSUSE, Fedora,
Debian, Ubuntu и Arch Linux, на обикновени компютри (x86-64) и на
64-битов ARM. Изберете системата си и какво искате по-долу и командите
се променят съответно. Поставете ги в терминал и това е всичко: след
това няма нищо за настройване или включване.

## Инсталиране от пакети {#from-a-distribution-package}

<div class="installer">
<p class="installer-step">1. Вашата система</p>
<div class="installer-choices" role="radiogroup" aria-label="1. Вашата система">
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
<p class="installer-step">2. Какво да се инсталира</p>
<div class="installer-choices installer-packages">
<span class="installer-fixed">Dragomand (винаги)</span>
<input type="checkbox" id="pk-krakoman"><label for="pk-krakoman">Кракоман, приложението за превод</label>
<input type="checkbox" id="pk-plasmoid"><label for="pk-plasmoid">Джаджа за панела на Plasma</label>
<input type="checkbox" id="pk-kcm"><label for="pk-kcm">Страница в Системните настройки на KDE</label>
<input type="checkbox" id="pk-kte"><label for="pk-kte">Приставка за Kate, KWrite и KDevelop</label>
<input type="checkbox" id="pk-models"><label for="pk-models">Всички езици офлайн (около 3 GB)</label>
</div>
<p class="installer-step">3. Копирайте тези команди в терминал</p>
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
<p class="f f-zypper installer-note"><code>zypper refresh</code> пита дали да се довери на ключа на хранилището; отговорете с <code>a</code>, за да му се доверява винаги.</p>
<p class="f f-dnf installer-note"><code>dnf</code> показва отпечатъка на ключа на хранилището при първа употреба и иска потвърждение.</p>
<p class="f f-apt installer-note">Ако <code>curl</code> липсва, първо го инсталирайте със <code>sudo apt install curl</code>.</p>
<p class="f f-pacman installer-note"><code>$arch</code> в реда <code>Server</code> се пише буквално: pacman го попълва сам.</p>
<p class="d d-twarm installer-note">Това е хранилището за Tumbleweed на 64-битов ARM (aarch64).</p>
</div>

Първата команда добавя хранилището на Dragomand; след това новите
версии и новите езикови модели пристигат с обичайните обновления на
системата. Хранилището е подписано и командите внасят ключа му. За да
добавите приложение по-късно, изпълнете само последната команда с името
на пакета му.

### Какво може да се инсталира {#desktop-applications}

| Избор | Пакет | Какво получавате |
|---|---|---|
| Dragomand | `dragomand` | Услугата за превод, командата `dragomanctl` и търсенето в KRunner и GNOME Shell. Всички останали пакети се нуждаят от него. |
| Кракоман | `krakoman` | [Кракоман](krakoman.md), приложение за превод: превод, докато пишете, документи, субтитри и текст от изображения. |
| Джаджа за панела на Plasma | `dragoman-plasmoid` | [Джаджата за Plasma](plasma-widget.md): малък преводач в панела. |
| Страница в Системните настройки на KDE | `dragoman-kcm` | [Модулът за Системните настройки](system-settings.md): памет, мрежа и инсталирани езици. |
| Приставка за Kate, KWrite и KDevelop | `dragoman-ktexteditor` | [Приставката за KTextEditor](ktexteditor.md): превод на избрания текст в редактора. |
| Всички езици офлайн | `dragomand-models-all` | Всички езикови модели, за компютри без интернет. Вижте [Езикови модели](#language-models). |

[Разширението за LibreOffice](libreoffice.md) не е пакет: инсталира се
от управлението на разширения в LibreOffice. Други начини да използвате
Dragomand, например клавишна комбинация за всяко приложение, са на
страницата [Интеграции](integrations.md).

## Опитайте {#nothing-to-enable}

```sh
dragomanctl translate -f bg -t en "Добро утро. Как си днес?"
```

Първият превод за даден език изтегля модела му от Mozilla, около 40 MB,
и го проверява. След това всичко работи без интернет. Още примери има в
[Бърз старт](quickstart.md).

Няма услуга за включване или стартиране. Dragomand стартира сам, когато
приложение има нужда от него, и спира отново след кратко бездействие.
`systemctl --user status dragomand.service` го показва само докато
работи.

Моделите се обновяват със системните пакети или когато изпълните
`dragomanctl update`. За седмична проверка за обновления на моделите
включете таймера:

```sh
systemctl --user enable --now dragomand-update.timer
```

Полезни команди:

```sh
dragomanctl pairs          # инсталирани и налични езикови двойки
dragomanctl install de-en  # изрично инсталиране на двойка
dragomanctl status         # състояние на демона, заредени модели, памет
dragomanctl remove de-en   # премахване на двойка от потребителското хранилище
```

## Езикови модели {#language-models}

Пакетът `dragomand` не съдържа модели: по подразбиране всяка езикова
двойка се изтегля от Mozilla при първата ѝ употреба, в домашната ви
папка. За компютри без мрежа или за да избегнете първото изтегляне,
инсталирайте пакети с модели. Има по един за всеки език, с име
`dragomand-model-` плюс кода на езика, съдържащ всички посоки между
този език и английския: `dragomand-model-bg`, `dragomand-model-de`,
`dragomand-model-zh-hans` и т.н. Преводът между два неанглийски езика
минава през английския, когато и двата са инсталирани. Пакетираните
модели са в системното хранилище само за четене
`/usr/share/dragomand/models` и се обновяват заедно със системата.

За да инсталирате всички езици наведнъж, инсталирайте
`dragomand-models-all`, мета пакет, който зависи от всички тях (около
3 GB), или изберете „Всички езици“ по-горе.

### Налични езици {#available-languages}

Mozilla публикува модели за 57 езика, всеки в двете посоки с
английския. Пакетите с модели към декември 2026 г.:

| Език | Пакет |
|---|---|
| Азербайджански | `dragomand-model-az` |
| Албански | `dragomand-model-sq` |
| Арабски | `dragomand-model-ar` |
| Африкаанс | `dragomand-model-af` |
| Баски | `dragomand-model-eu` |
| Беларуски | `dragomand-model-be` |
| Бенгалски | `dragomand-model-bn` |
| Босненски | `dragomand-model-bs` |
| Български | `dragomand-model-bg` |
| Виетнамски | `dragomand-model-vi` |
| Галисийски | `dragomand-model-gl` |
| Гръцки | `dragomand-model-el` |
| Гуджарати | `dragomand-model-gu` |
| Датски | `dragomand-model-da` |
| Естонски | `dragomand-model-et` |
| Иврит | `dragomand-model-he` |
| Индонезийски | `dragomand-model-id` |
| Исландски | `dragomand-model-is` |
| Испански | `dragomand-model-es` |
| Италиански | `dragomand-model-it` |
| Каннада | `dragomand-model-kn` |
| Каталонски | `dragomand-model-ca` |
| Китайски (опростен) | `dragomand-model-zh-hans` |
| Китайски (традиционен) | `dragomand-model-zh-hant` |
| Корейски | `dragomand-model-ko` |
| Латвийски | `dragomand-model-lv` |
| Литовски | `dragomand-model-lt` |
| Малайски | `dragomand-model-ms` |
| Малаялам | `dragomand-model-ml` |
| Маратхи | `dragomand-model-mr` |
| Немски | `dragomand-model-de` |
| Нидерландски | `dragomand-model-nl` |
| Норвежки (букмол) | `dragomand-model-nb` |
| Персийски | `dragomand-model-fa` |
| Полски | `dragomand-model-pl` |
| Португалски | `dragomand-model-pt` |
| Румънски | `dragomand-model-ro` |
| Руски | `dragomand-model-ru` |
| Словашки | `dragomand-model-sk` |
| Словенски | `dragomand-model-sl` |
| Сръбски | `dragomand-model-sr` |
| Тагалог | `dragomand-model-tl` |
| Тайски | `dragomand-model-th` |
| Тамилски | `dragomand-model-ta` |
| Телугу | `dragomand-model-te` |
| Турски | `dragomand-model-tr` |
| Уйгурски | `dragomand-model-ug` |
| Украински | `dragomand-model-uk` |
| Унгарски | `dragomand-model-hu` |
| Урду | `dragomand-model-ur` |
| Фински | `dragomand-model-fi` |
| Френски | `dragomand-model-fr` |
| Хинди | `dragomand-model-hi` |
| Хърватски | `dragomand-model-hr` |
| Чешки | `dragomand-model-cs` |
| Шведски | `dragomand-model-sv` |
| Японски | `dragomand-model-ja` |

Беларуски, тагалог и уйгурски са нови от декември 2026 г., а албанският
и азербайджанският получиха липсващата си посока (от английски на
албански и от азербайджански на английски). Новите езици се появяват тук
и в хранилищата, когато Mozilla ги пусне; `dragomanctl pairs` показва
какво може да изтегли вашата инсталация в момента.

## Изисквания {#requirements}

- Линукс със сесийна шина D-Bus (всяка съвременна работна среда има).
- x86-64 или 64-битов ARM. Пакетите са за базовото ниво x86-64-v2;
  двигателят разпознава AVX2 и AVX-512 по време на работа, така че
  пакетите остават бързи на по-нови процесори.
- Около 40 MB диск за всяка инсталирана езикова двойка.
- Около 260 MiB памет за всяка заредена двойка. Паметта по подразбиране
  е 512 MiB, достатъчно за две заредени двойки.

Пакетите се изграждат в
[openSUSE Build Service](https://build.opensuse.org/package/show/home:blago:dragomand/dragomand),
за 64-битов ARM на всички дистрибуции без openSUSE Slowroll и Arch
Linux.

## От изходен код

Изходният код е в
[github.com/VuteTech/dragomand](https://github.com/VuteTech/dragomand).
Два етапа: двигателят на C++, после работното пространство на Rust.

```sh
git clone https://github.com/VuteTech/dragomand.git
cd dragomand
cmake -S engine -B engine/build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build engine/build
DRAGOMAN_ENGINE_LIB_DIR=$PWD/engine/build cargo build --release --workspace
```

Необходими са CMake, Ninja, компилатор на C++17, обикновена реализация
на CBLAS (препоръчва се OpenBLAS; Intel MKL нарочно не се използва) и
Rust 1.89 или по-нов. Бележките за пакетиращите са в `docs/packaging.md`
в хранилището.

Обикновеното `cargo build` отчита версия за разработка `0.0.0-dev`;
версиите на изданията идват от етикета в git и се вписват в архива на
изданието. За да изградите пакета за Arch от копие на хранилището вместо
от хранилището за пакети, вижте коментара в началото на
`packaging/obs/PKGBUILD`.
