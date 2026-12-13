# KeySwitch 0.82.0

## Русский

В этом выпуске новая модель слов из букв и цифр. Числа с русскими единицами (`6кг`, `12шт`, `2ч`, `10л`) и названия вроде `М4` и `В6`, набранные правильно, намного реже превращаются в латиницу, а `ps5`, `p67` и `rtx4090`, набранные в русской раскладке, чаще переводятся.

### Файлы выпуска

- `KeySwitch-Setup-0.82.0-x64.exe` — установщик для Windows 10/11 x64. Он не подписан сертификатом издателя: SmartScreen покажет предупреждение.
- `KeySwitch-0.82.0-windows-x64.zip` — переносимый архив для Windows x64.
- `KeySwitch-Setup-0.82.0-arm64.exe` — установщик для Windows 11 на ARM. Тоже не подписан сертификатом издателя.
- `KeySwitch-0.82.0-windows-arm64.zip` — переносимый архив для Windows на ARM.
- `KeySwitch-Setup-0.82.0-x86.exe` — установщик для 32-битной Windows 10. Тоже не подписан сертификатом издателя.
- `KeySwitch-0.82.0-windows-x86.zip` — переносимый архив для 32-битной Windows.
- `keyswitch_0.82.0_amd64.deb` — Ubuntu/Xubuntu и Linux Mint 22 (Cinnamon), сеанс X11 или Wayland (GNOME, KDE Plasma 6, sway). Если стоит 0.28.0 или новее, эта версия придёт через обычное обновление системы.
- `KeySwitch-0.82.0-macos-arm64.zip` — Mac на Apple Silicon (M1 и новее), macOS 13 и новее.
- `KeySwitch-0.82.0-macos-x86_64.zip` — Mac на процессоре Intel, macOS 13 и новее.
- `SHA256SUMS` — контрольные суммы всех файлов; сверьте их перед установкой.

Архив для Mac нужен ровно один: сборка для Apple Silicon не запускается на Intel и наоборот.

### Что изменилось

- Число с русской единицей, набранное правильно, намного чаще остаётся как набрано: `возьми 6кг яблок` больше не становится `возьми 6ru яблок`, `осталось 12шт на складе` — `осталось 12in на складе`, `через 2ч буду` — `через 2x буду`, `налил 10л воды` — `налил 10k воды`, а `Стоит 12р за штуку` в браузере — `Стоит 12h за штуку`. На 2 464 проверочных фразах с часами, литрами, килограммами, штуками и другими единицами 0.81.0 портила 415, новая версия — 6.
- То же для дорог, витаминов и других названий из заглавной буквы с цифрами: `трасса М3 платная` больше не становится `трасса V3 платная`, `выезд на М4 закрыт` — `выезд на V4 закрыт`, а `витамин В6 выпил` — `витамин D6 выпил`.
- Латинское название из букв и цифр, набранное в русской раскладке, чаще переводится: `сыну на новый год купили ps5` (раньше оставалось `зы5`), `проверь p67 ещё раз` (`з67`), `rtx4090 стоит как подержанная машина` (`кеч4090`), `ddr5 подешевела` (`ввк5`), `взял s23 на распродаже` (`ы23`), `обжал rj45 заново` (`ко45`).
- Слово сразу после числа с точкой в начале сообщения решается как обычное: `2ю неделю жду` — это `2. неделю жду`. Раньше на таком слове происходила ошибка, и программа его пропускала.
- Backspace сразу после исправления двух слов открывает для правки только последнее из них. Раньше оба слова вместе со следующей буквой проверялись как одно слово с пробелом внутри.

### Если нужно вернуться на 0.81.0

- Windows: выключите в настройках «Автоматически устанавливать обновления» и поставьте поверх `KeySwitch-Setup-0.81.0-<архитектура>.exe` со [страницы выпуска 0.81.0](https://github.com/olegius88/keyswitch/releases/tag/v0.81.0).
- Ubuntu: `sudo apt install --allow-downgrades keyswitch=0.81.0`, затем `sudo apt-mark hold keyswitch`, чтобы система не обновила его снова.
- Mac: замените программу архивом 0.81.0.

### Модель

- Новая контекстная модель `context-v3-06ca5ad8ca8f` вместо `context-v3-c16dd6e10152`. Модели префиксов и намерений те же: `prefix-v5-daeb02b15087` и `intent-v1-8bccdf50b028`.

## English

This release brings a new model of words made of letters and digits. Numbers with Russian units (`6кг`, `12шт`, `2ч`, `10л`) and names such as `М4` and `В6`, typed right, turn into Latin letters far less often, and `ps5`, `p67` and `rtx4090` typed in the Russian layout are converted more often.

### Release files

- `KeySwitch-Setup-0.82.0-x64.exe` — the installer for Windows 10/11 x64. It carries no publisher certificate: SmartScreen will warn about it.
- `KeySwitch-0.82.0-windows-x64.zip` — the portable archive for Windows x64.
- `KeySwitch-Setup-0.82.0-arm64.exe` — the installer for Windows 11 on ARM. It carries no publisher certificate either.
- `KeySwitch-0.82.0-windows-arm64.zip` — the portable archive for Windows on ARM.
- `KeySwitch-Setup-0.82.0-x86.exe` — the installer for 32-bit Windows 10. It carries no publisher certificate either.
- `KeySwitch-0.82.0-windows-x86.zip` — the portable archive for 32-bit Windows.
- `keyswitch_0.82.0_amd64.deb` — Ubuntu/Xubuntu and Linux Mint 22 (Cinnamon), an X11 or Wayland session (GNOME, KDE Plasma 6, sway). With 0.28.0 or newer installed, this version arrives through the usual system update.
- `KeySwitch-0.82.0-macos-arm64.zip` — a Mac on Apple Silicon (M1 and newer), macOS 13 and newer.
- `KeySwitch-0.82.0-macos-x86_64.zip` — a Mac on an Intel processor, macOS 13 and newer.
- `SHA256SUMS` — the checksums of every file; check them before installing.

Exactly one Mac archive is the right one: the Apple Silicon build does not run on Intel and the other way round.

### Changed

- A number with a Russian unit typed right stays as typed far more often: `возьми 6кг яблок` no longer becomes `возьми 6ru яблок`, `осталось 12шт на складе` `осталось 12in на складе`, `через 2ч буду` `через 2x буду`, `налил 10л воды` `налил 10k воды`, nor, in a browser, `Стоит 12р за штуку` `Стоит 12h за штуку`. Of 2 464 test phrases with hours, litres, kilograms, pieces and other units, 0.81.0 spoiled 415 and this version 6.
- The same holds for roads, vitamins and other names of one capital letter and digits: `трасса М3 платная` no longer becomes `трасса V3 платная`, `выезд на М4 закрыт` `выезд на V4 закрыт`, nor `витамин В6 выпил` `витамин D6 выпил`.
- A Latin name of letters and digits typed in the Russian layout is converted more often: `сыну на новый год купили ps5` (it stayed `зы5`), `проверь p67 ещё раз` (`з67`), `rtx4090 стоит как подержанная машина` (`кеч4090`), `ddr5 подешевела` (`ввк5`), `взял s23 на распродаже` (`ы23`), `обжал rj45 заново` (`ко45`).
- A word right after a number with a full stop that opens a message is decided as any other: `2ю неделю жду` is `2. неделю жду`. The program failed on such a word and skipped it.
- Backspace right after a correction of two words reopens the last of them alone. Both words used to be judged with the next letter typed as one word with a space inside.

### Going back to 0.81.0

- Windows: turn off «Автоматически устанавливать обновления» (install updates automatically) in the settings and install `KeySwitch-Setup-0.81.0-<architecture>.exe` from the [0.81.0 release page](https://github.com/olegius88/keyswitch/releases/tag/v0.81.0).
- Ubuntu: `sudo apt install --allow-downgrades keyswitch=0.81.0`, then `sudo apt-mark hold keyswitch` so that the system does not update it again.
- Mac: replace the program with the 0.81.0 archive.

### Model

- The new context model `context-v3-06ca5ad8ca8f` replaces `context-v3-c16dd6e10152`. The prefix and layout-intent models stay `prefix-v5-daeb02b15087` and `intent-v1-8bccdf50b028`.
