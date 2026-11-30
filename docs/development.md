# Разработка и выпуск

## Среда сборки

Используйте Windows x64 MSVC, MSVC Build Tools с Windows SDK (`rc.exe`), PowerShell 7
и Rust той же версии, что в [Windows CI](../.github/workflows/release.yml).
Подставьте версию из CI в `rustup toolchain install <версия> --profile minimal --component rustfmt --component clippy`.
Затем в корне checkout выполните `rustup override set <версия>`.
Для проверки PE/ZIP нужен Python 3.10+. При нестандартной установке SDK задайте
`QRT_RC` полным путём к `rc.exe`.

## Локальные проверки

После изменения приложения выполните из корня checkout:

```powershell
cargo fmt --check --manifest-path src/QuickRemoteToolkit.Rust/Cargo.toml
cargo clippy --locked --manifest-path src/QuickRemoteToolkit.Rust/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src/QuickRemoteToolkit.Rust/Cargo.toml
cargo clippy --locked --manifest-path src/QuickRemoteToolkit.Rust/Cargo.toml --features ui-qa --bin qrt-ui-qa -- -D warnings
cargo build --release --locked --manifest-path src/QuickRemoteToolkit.Rust/Cargo.toml
./src/QuickRemoteToolkit.Rust/build.ps1 -OutputDirectory ./publish-rust
python ./src/QuickRemoteToolkit.Rust/tests/verify-artifact.py ./publish-rust/QuickRemoteToolkitRust.exe ./publish-rust/QuickRemoteToolkit.Rust-win-x64.zip ./publish-rust/validation.json
```

`build.ps1` собирает EXE со статическим CRT, встраивает иконку, Windows version
metadata и manifest PerMonitorV2/asInvoker, формирует ZIP с фиксированными timestamps.
Затем запустите smoke-тест архива из отдельного каталога. При повторе выберите новый
`-OutputDirectory`.

```powershell
./src/QuickRemoteToolkit.Rust/tests/portable-smoke.ps1 -Archive ./publish-rust/QuickRemoteToolkit.Rust-win-x64.zip -OutputDirectory ./publish-rust/smoke
```

Smoke проверяет запуск распакованного EXE, версию окна, штатное завершение и
совместимость настроек на отдельном AppData и тестовом CSV. Запуск на чистой
машине без средств разработки проверяется отдельно.

Для изменений интерфейса пройдите [чек-лист UI](ui-parity-checklist.md).
Сетевые интеграции проверяйте отдельно на явно разрешённых тестовых ПК.
Для изменённых удалённых команд проверьте ручной эквивалент на таком ПК.
Укажите в отчёте проверенную среду и фактическое покрытие.

## Выпуск

1. Установите версию в [Cargo.toml](../src/QuickRemoteToolkit.Rust/Cargo.toml)
   и синхронизируйте `Cargo.lock`. UI, Windows metadata и скрипт упаковки
   извлекают версию автоматически.
2. Обновите [CHANGELOG](../CHANGELOG.md) и добавьте `docs/releases/<версия>.md`.
   Пройдите локальные проверки и PR с применимыми проверками и review.
   Дождитесь успешного CI итогового коммита `main`.
3. При разрешении на выпуск поставьте на проверенный коммит новый тег
   `v<версия>`. В шаблоне замените значения версии и SHA.

   ```powershell
   git tag -a v<версия> <проверенный-main-sha> -m "Release <версия>"
   git push origin v<версия>
   ```

4. [Workflow](../.github/workflows/release.yml) также принимает числовые теги.
   Он сверяет версию и исходный коммит, требует чистое дерево сборки и публикует
   стабильный GitHub Release с ZIP, `SHA256SUMS` и `BUILD-INFO.json`.
   Скачайте опубликованный ZIP и сверьте его SHA-256 через `Get-FileHash`
   с `SHA256SUMS`. Сверьте версию и коммит с `BUILD-INFO.json` и запустите
   smoke-тест для скачанного архива.
