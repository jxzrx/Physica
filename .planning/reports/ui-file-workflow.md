# UI file workflow — Agent07

Дата: 2026-12-11. Owner/implementer: Agent07. Worktree: `/tmp/opencode/physica-ui-file-workflow`, branch `task/ui-file-workflow`, base `cbe6886`.

## Scope и acceptance

Разрешённые authored paths: `crates/physica-ui/src/app.rs`, этот report. Зависимости: существующие runtime request IDs / `CommandFinished` / full `ReadObservations`, project DTO validation + atomic save + CSV writer, rfd 0.18, crossbeam-channel, egui 0.38. Новых dependencies и изменений контрактов нет. Runtime budget и pendulum energy принадлежат lead.

Acceptance: dialogs и project/CSV I/O выполняются вне UI thread; одновременно допускается одна файловая операция; cancel/error освобождают workflow для retry; успешное open и смена project path зависят от configure ack; identity/description проекта сохраняются; REC-02 не стирает новый draft; есть exact Ctrl+Shift+E, UI step limit с точным Some/None roundtrip и headless regression coverage.

## Реализация

- Все три `rfd::FileDialog` запускаются внутри `std::thread::Builder::spawn`, вместе с соответствующими load/save operations. Result queue — `crossbeam_channel::bounded(1)`; `poll_file_operation` использует только `try_recv`. Создание thread, worker disconnect, filesystem/validation errors и отмена возвращают recoverable status. На UI thread нет dialog, project load/save или CSV serialization/write.
- Один `Option<FileOperation>` покрывает dialog/I/O worker и ожидание retained observations. Проверки на входе, disabled file buttons и блокировка inspector/apply/open исключают вторую операцию, в том числе через hotkeys. Ожидание configure также блокирует file actions и inspector. Обычные run/pause/step/reset и repaint продолжают работать.
- CSV destination prompt тоже background. После выбора UI посылает full `ReadObservations`; disk worker начинается только после matching successful runtime ack и получения `RecordedRun`. Export не использует coalesced UI snapshot/plot preview. Финальный статус содержит фактически записанный sample count, путь и simulated provenance.
- Open не меняет draft, identity и `project_path` при загрузке или enqueue. Pending configuration хранит submitted project и предполагаемый путь; изменения применяются только после matching `CommandFinished { result: Ok(()) }`. При failure/enqueue rejection остаётся исходный проект/draft.
- Project ID/title/description хранятся в приложении и сохраняются при open → save. Save status обновляется только после результата disk worker; saving draft не означает runtime apply и не очищает dirty.
- REC-02: помимо disabled inspector и guard в `apply_parameters`, matching apply ack сравнивает параметры, dt и max_steps с отправленным draft. Более поздний programmatic draft остаётся dirty и не перезаписывается следующим runtime snapshot. Неверный request ID не закрывает pending request.
- Добавлен checkbox finite step limit + maximum-step control. None передаётся в runtime и project DTO без подмены; default 20 000 выбирается только при явном включении checkbox. Rendering не clamp-ит ранее загруженные параметры/dt/count к диапазонам drag controls.
- Ctrl+Shift+E использует `Modifiers::COMMAND | Modifiers::SHIFT` и `matches_exact` на Key event, поскольку обычный `consume_key` игнорирует лишний Alt/Shift. Hotkey указан в inspector help.

Основание для thread dialogs прочитано локально: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rfd-0.18.0/src/lib.rs:79-86`: rfd поддерживает вызов dialog с background thread в windowed application. Actual Wayland responsiveness/portal integration проверяет lead.

## Headless tests

В `app.rs` теперь 11 tests (10 новых, существующий расширен без ослабления assertions):

1. Узкий/широкий workbench и actual worker configuration ack; исходный `output.textures_delta.clear()` сохранён.
2. Delayed ack после нового draft; guards запрещают второй apply/open/save/CSV; чужой ack не завершает configuration; новый draft не теряется после snapshot.
3. Actual rejected dt configuration сохраняет draft/dirty и освобождает apply для correction.
4. File task работает на другом thread и ждёт gate, пока UI frame продолжает рисоваться; повторные actions не создают второй worker; cancel освобождает slot.
5. File poll обрабатывает Empty, failure, cancel каждого action и channel disconnect, сохраняя project path/draft.
6. Background load без dialogs → delayed configure ack → rendering → save по известному пути сохраняет ID/title/description/parameters и `None`, `Some(37)`, `Some(u64::MAX - 1)`. Loaded values вне drag range не меняются от отрисовки.
7. Valid project DTO с непредставимой начальной энергией получает actual runtime rejection: path/draft не меняются. Enqueue при отсутствующем runtime также не принимает открытый проект.
8. Actual disk-save failure по пути без parent directory позволяет retry по корректному known path без dialogs и без потери draft.
9. После 12 actual runtime steps stale UI snapshot всё ещё содержит одну observation; CSV после read ack содержит все 13 retained angle samples, включая t=0.12 s, и simulated marker. До ack disk write не начинается.
10. Rejected observation ack, чужой request ID и disconnected reply освобождают CSV workflow корректно.
11. Exact export modifiers: plain E/Command+E/extra Alt не принимаются; Command+Shift+E и Linux Ctrl+Command+Shift+E принимаются.

Все новые `ctx.run_ui` tests также явно очищают `textures_delta`.

## Проверки и передача lead

Выполнено: direct `rustfmt --edition 2024 crates/physica-ui/src/app.rs`; `rustfmt --edition 2024 --check crates/physica-ui/src/app.rs`; `git diff --check`. Проверки форматирования/whitespace успешны.

Cargo/build/tests/clippy и GUI не запускались по прямому заданию: ресурсы сериализует lead. Поэтому этот report не утверждает успешного выполнения Rust tests, typecheck или Wayland verification. Существующие physics equations/runtime APIs не менялись; это не независимая научная верификация.

Lead: после интеграции выполнить последовательно targeted `cargo test -p physica-ui -j 2`, обязательные workspace checks и live Wayland open/save/CSV cancel/success/error, screenshot. State/tasks/NIGHTLY_REPORT оставлены integration owner, поскольку не входят в ownership Agent07.
