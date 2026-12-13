# KeySwitch 0.82.1

## Русский

Исправление для Mac: команды для выделенного текста (сменить раскладку, регистр, транслитерация) работают в Chrome, Firefox и программах на Electron, таких как VS Code и Claude. В Windows и Linux ничего не изменилось.

### Файлы выпуска

- `KeySwitch-Setup-0.82.1-x64.exe` — установщик для Windows 10/11 x64. Он не подписан сертификатом издателя: SmartScreen покажет предупреждение.
- `KeySwitch-0.82.1-windows-x64.zip` — переносимый архив для Windows x64.
- `KeySwitch-Setup-0.82.1-arm64.exe` — установщик для Windows 11 на ARM. Тоже не подписан сертификатом издателя.
- `KeySwitch-0.82.1-windows-arm64.zip` — переносимый архив для Windows на ARM.
- `KeySwitch-Setup-0.82.1-x86.exe` — установщик для 32-битной Windows 10. Тоже не подписан сертификатом издателя.
- `KeySwitch-0.82.1-windows-x86.zip` — переносимый архив для 32-битной Windows.
- `keyswitch_0.82.1_amd64.deb` — Ubuntu/Xubuntu и Linux Mint 22 (Cinnamon), сеанс X11 или Wayland (GNOME, KDE Plasma 6, sway). Если стоит 0.28.0 или новее, эта версия придёт через обычное обновление системы.
- `KeySwitch-0.82.1-macos-arm64.zip` — Mac на Apple Silicon (M1 и новее), macOS 13 и новее.
- `KeySwitch-0.82.1-macos-x86_64.zip` — Mac на процессоре Intel, macOS 13 и новее.
- `SHA256SUMS` — контрольные суммы всех файлов; сверьте их перед установкой.

Архив для Mac нужен ровно один: сборка для Apple Silicon не запускается на Intel и наоборот.

### Что изменилось

- Chrome, Firefox и программы на Electron не сообщают macOS, какой текст выделен, и команды там отказывали с сообщением «Выделение не прочитано: программа не сообщает выделенный текст». Теперь выделение копируется (`Cmd+C`), результат вставляется на его место (`Cmd+V`) и снова выделяется, а в буфер обмена возвращается то, что там было. Если ничего не выделено, ничего не меняется.
- В Chrome с включённым доступом для вспомогательных программ те же команды сообщали об успехе и переключали раскладку, а текст оставался прежним. Теперь текст меняется.
- В терминалах (Terminal, iTerm2, Warp и других) команды для выделенного текста теперь отказывают, как в Windows: выделен там уже напечатанный текст, а результат попадал в командную строку.

### Если нужно вернуться на 0.82.0

- Windows: выключите в настройках «Автоматически устанавливать обновления» и поставьте поверх `KeySwitch-Setup-0.82.0-<архитектура>.exe` со [страницы выпуска 0.82.0](https://github.com/olegius88/keyswitch/releases/tag/v0.82.0).
- Ubuntu: `sudo apt install --allow-downgrades keyswitch=0.82.0`, затем `sudo apt-mark hold keyswitch`, чтобы система не обновила его снова.
- Mac: замените программу архивом 0.82.0.

### Модель

- Модели те же, что в 0.82.0: `context-v3-06ca5ad8ca8f`, `prefix-v5-daeb02b15087` и `intent-v1-8bccdf50b028`.

## English

A fix for the Mac: the commands for selected text (change the layout, the case, transliterate) work in Chrome, Firefox and the programs built on Electron, such as VS Code and Claude. Nothing changes on Windows and Linux.

### Release files

- `KeySwitch-Setup-0.82.1-x64.exe` — the installer for Windows 10/11 x64. It carries no publisher certificate: SmartScreen will warn about it.
- `KeySwitch-0.82.1-windows-x64.zip` — the portable archive for Windows x64.
- `KeySwitch-Setup-0.82.1-arm64.exe` — the installer for Windows 11 on ARM. It carries no publisher certificate either.
- `KeySwitch-0.82.1-windows-arm64.zip` — the portable archive for Windows on ARM.
- `KeySwitch-Setup-0.82.1-x86.exe` — the installer for 32-bit Windows 10. It carries no publisher certificate either.
- `KeySwitch-0.82.1-windows-x86.zip` — the portable archive for 32-bit Windows.
- `keyswitch_0.82.1_amd64.deb` — Ubuntu/Xubuntu and Linux Mint 22 (Cinnamon), an X11 or Wayland session (GNOME, KDE Plasma 6, sway). With 0.28.0 or newer installed, this version arrives through the usual system update.
- `KeySwitch-0.82.1-macos-arm64.zip` — a Mac on Apple Silicon (M1 and newer), macOS 13 and newer.
- `KeySwitch-0.82.1-macos-x86_64.zip` — a Mac on an Intel processor, macOS 13 and newer.
- `SHA256SUMS` — the checksums of every file; check them before installing.

Exactly one Mac archive is the right one: the Apple Silicon build does not run on Intel and the other way round.

### Changed

- Chrome, Firefox and the programs built on Electron do not tell macOS what is selected, and the commands were refused there with «Выделение не прочитано: программа не сообщает выделенный текст» (the selection was not read: the program does not tell the selected text). The selection is copied with `Cmd+C` now, the result is pasted over it with `Cmd+V` and selected again, and the clipboard gets back what it held. With nothing selected nothing changes.
- In Chrome with the access for assistive programs on, the same commands reported success and switched the layout, and the text stayed as it was. The text is changed now.
- In a terminal (Terminal, iTerm2, Warp and others) the commands for selected text are refused, as on Windows: a selection there is of text already printed, and the result went into the command line.

### Going back to 0.82.0

- Windows: turn off «Автоматически устанавливать обновления» (install updates automatically) in the settings and install `KeySwitch-Setup-0.82.0-<architecture>.exe` from the [0.82.0 release page](https://github.com/olegius88/keyswitch/releases/tag/v0.82.0).
- Ubuntu: `sudo apt install --allow-downgrades keyswitch=0.82.0`, then `sudo apt-mark hold keyswitch` so that the system does not update it again.
- Mac: replace the program with the 0.82.0 archive.

### Model

- The models are those of 0.82.0: `context-v3-06ca5ad8ca8f`, `prefix-v5-daeb02b15087` and `intent-v1-8bccdf50b028`.
