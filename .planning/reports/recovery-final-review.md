# Recovery final review — независимый Agent 12/14

**Итог: scoped PASS. REC-01–REC-05 CLOSED для конкретных ранее описанных воспроизведений.** Проверенные corrections закрывают delayed-ack/draft loss, finite CSV parameters/run identity и silent normalized-covariance underflow. Open/save/CSV workflow проходит независимый static review в указанном ниже scope. Новых конкретных blocker findings не обнаружено; severity/reproduction для нового blocker отсутствуют. Это разрешение прежних findings, не сертификация всего f64 domain или всего приложения.

## Объект, независимость и evidence

- Reviewer не является автором реализации. Единственный authored path — этот report в `/tmp/opencode/physica-recovery-final-review`, branch `task/recovery-final-review`, base `f281521f4bb87d17497c7f48a8d4a8598df09785`. Product code, STATE/tasks и чужие изменения не изменялись; subagents не запускались.
- Прочитан **актуальный main working tree** `/home/convulsive/Documents/Default Project`. При первоначальном чтении HEAD был `f281521f4bb87d17497c7f48a8d4a8598df09785`; при повторной сверке 2026-12-11 06:09:51 UTC — `544b5729dcc61ede55d0fe33145f05624b169e5b`. Проверенные source bytes остались теми же. Analysis/export corrections всё ещё были uncommitted, поэтому один HEAD их не идентифицирует.
- Прочитаны AGENTS.md, UI app.rs полностью, analysis/lib.rs, project/lib.rs и export.rs, runtime session/worker, pendulum, core model/observation contracts; plot_panel.rs — archive/preview boundary. Предыдущий независимый follow-up прочитан из `/home/convulsive/.local/share/opencode/worktree/644c54/physica-review/.planning/reports/recovery-independent-review-follow-up.md`, SHA-256 `a941eae95dcb718eeb5d8a8a2f1974d7a84958bdafcf1c3554a9dec032572a7a`.
- Cargo, builds, installations, Rust tests, clippy, formatter, GUI и native dialogs **не запускались**. Сообщённые основной сессией `cargo test --workspace --locked -j2`, **87 tests (86 unit + 1 integration)** — внешнее execution evidence, не собственный запуск или независимо проверенный log reviewer. Наличие прочитанных Rust regressions ниже означает source coverage, а не их execution reviewer.
- Reviewer независимо выполнил Python 3.14.10 / binary64 (53-bit mantissa): exact `Fraction` OLS reference, reduction covariance guard, energy arithmetic и конечное перечисление abstract snapshot/ack schedules. Эти проверки не исполняют Rust; численные energy examples — simulated.

SHA-256 относительно main, сняты 06:08:55 UTC и повторно совпали 06:09:51 UTC:

| Source | SHA-256 |
| --- | --- |
| `crates/physica-ui/src/app.rs` | `1854db966ff1f79fbb636e1e08574d4d63428a1b1d74e93d0a13f4ca59e433a4` |
| `crates/physica-analysis/src/lib.rs` | `5ab1ab091b6ab28fb0eca466fe065c649dac16e05b17fec65f0025210bdcf764` |
| `crates/physica-project/src/export.rs` | `af8f9656646dcbb5e94d41b5eca631d2a2756426743d450221c6754f0087b024` |
| `crates/physica-project/src/lib.rs` | `3f5bac2a2196aaa75d118a3db2a44e24a756da3f2dbc0f567b34a82d0c05295a` |
| `crates/physica-runtime/src/session.rs` | `037a97046cef16d51c928339dd76529ad77302aca41902174e3f39d5908366ec` |
| `crates/physica-runtime/src/worker.rs` | `020c74e91b5496638f05076ac58860985a5409c9cf72474a77303f48a846e8bf` |
| `crates/physica-classical/src/pendulum.rs` | `f34e2dc735fbf8483234906a5a7e95bb4b341f4b0959ce82a67003a748de64d7` |
| `crates/physica-core/src/model.rs` | `b19332ea506a22d9f9fea74307ded37beb9b01e3d9acf8a7a775dbbfd7961aff` |
| `crates/physica-core/src/observation.rs` | `4503c878c2a4ddd06e2741c4455716a2bf2f8d90e3c000a6d90fb479f2a12671` |
| `crates/physica-ui/src/plot_panel.rs` | `04a2243abc9af7aa9a5ce0fff08b4782c5d506acf89dcbc5397850b6a1323ccf` |
| `Cargo.toml` | `e881ebd120001994de6ffb895377b67a0d0de9db4eef264b13ef6c3e6692ec3b` |
| `Cargo.lock` | `c9541280c5b1b214209a09e5c8233c4f6aa0e3f72fc9e64b1ad990341c804f04` |
| `AGENTS.md` | `c8fdfe11b7a122a528f822998a484c8377a40a0e8d1ad6b1bcff70c23e2e08cb` |

Номера строк относятся к этим bytes. Последующие source changes автоматически этим verdict не покрываются.

## REC-02 — CLOSED: draft и snapshot/ack ordering

`app.rs:11-15, 298-320` сохраняет request ID и **полную отправленную конфигурацию**. `:193-224` снимает pending только для matching ID; successful Apply сравнивает текущие parameters, dt и max_steps с submitted. Новая правка остаётся dirty, поэтому snapshot не может её затереть. Inspector заблокирован при pending operation (`:633-690`), а Apply/open/save/CSV также самостоятельно проверяют idle (`:263-282`): защита действует и для shortcut/programmatic entry points.

Атака прежним сценарием: отправить length=2, до ack иметь более новый draft length=3, dt=.003, max_steps=None; доставить unrelated success, затем matching success и snapshot length=2. Unrelated ID не снимает pending; matching ack обнаруживает отличие submitted/current и оставляет dirty=true. `drain_runtime:168-183` не переписывает новый draft. Rejected Apply также не очищает dirty и сохраняет значения для коррекции. Busy/Closed не создают pending и не выдают enqueue за applied.

Порядок каналов проверен отдельно: worker делает **apply → reliable ack enqueue → snapshot publish** (`worker.rs:148-163`); UI получает snapshots, затем events, применяет snapshot guard до handlers (`app.rs:155-188`). Возможные случаи:

| Доставка | Почему draft не теряется |
| --- | --- |
| Старый snapshot до matching ack | Пока pending=true, его параметры не копируются в inspector. |
| Новый snapshot до обработки ack | Он также не меняет pending draft; ack сравнивает именно submitted/current. |
| Ack обработан до нового snapshot | При неизменном draft inspector уже содержит submitted; следующий snapshot подтверждает его. При новом draft dirty=true блокирует копирование. |
| Старый snapshot якобы после committed нового | Worker один, snapshot channel FIFO/coalesced; старый snapshot, доступный в предыдущем drain, уже изъят. Worker не публикует прежнюю конфигурацию после применения новой. |

Независимая abstract reduction перечислила все `C(9,3)=84` interleavings worker `[apply, ack, publish]` с двумя UI frames `[snapshot drain, event drain, handler]`, соблюдая порядок каждого участника, затем final quiescent drain. Каждый порядок проверен для unchanged draft и newer draft — **168 checks PASS**. Initial channel содержит старую конфигурацию; publish заменяет её новой. Инварианты: pending снят после matching completion; unchanged draft остаётся submitted/clean; newer draft сохраняет length/dt/None и dirty. Это ограниченная проверка выбранных атомарных границ, не exhaustive execution всех Rust thread schedules.

Прочитанные regressions `delayed_configuration_ack_preserves_newer_draft_and_blocks_other_operations` и `rejected_configuration_keeps_draft_available_for_correction` проверяют прежний reproduction и rejection. Их source согласован с изложенным reasoning.

## Open/save/CSV — scoped PASS, static

Dialogs, project load/save, JSON/CSV encoding и filesystem writes выполняются в `physica-file` thread (`app.rs:342-400, 483-518, 598-610`). UI использует `try_command`/`try_recv`, не ждёт result, repaint запрашивается каждые 16 ms. `file_operation` сохраняется при Empty; одновременно разрешена одна file/configuration operation. Это source proof расположения blocking work вне egui thread, не измерение frame latency.

| Сценарий | Проверенное поведение и source |
| --- | --- |
| Open: cancel / parse или validation error | Completion освобождает operation и даёт cancel/recovery status; draft, identity и project_path не принимаются (`:529-580`). `load` выполняет project/schema validation до результата. |
| Open: valid file, worker ещё не подтвердил | Только SetConfiguration queued; path/identity/inspector прежние (`:542-555`). `Opened` status ещё не выдаётся. |
| Open: matching success | Только тогда `accept_opened_project` принимает parameters, dt, max_steps, project_id/title/description и path, очищает dirty (`:202-203, 403-425`). |
| Open: queue Busy/Closed, worker unavailable или matching rejection | Новый pending либо не создаётся, либо снимается с явной ошибкой; прежние path/identity/draft остаются. Runtime candidate state/observation проверяются до commit. |
| Save: known path / new destination | Снимок authoring draft и прежний path захвачены перед запуском thread. Known path не открывает dialog. Новый path становится project_path **только** после successful save result (`:362-374, 538-541`). |
| Save: cancel / validation / write / rename failure | Не возникает `Saved`, operation освобождается, path/draft не изменяются. Save не применяет draft к runtime и не очищает parameter_dirty; retry доступен. |
| File worker spawn failure / disconnected result | Явный operation-specific recovery error; состояние не выдаётся за успешный save/open (`:508-527, 578-580`). |
| CSV: cancel / destination selected | Cancel освобождает operation; destination запускает отдельный ReadObservations request. CSV нигде не присваивает project_path или project identity (`:557-573`). |
| CSV: reply/ack ordering | Reply channel bounded(1); runtime кладёт RecordedRun до ack. UI ждёт **matching successful ack**, даже если reply уже готов; unrelated ID не разрешает запись (`:225-239, 582-624`). Затем запись идёт в file thread. |
| CSV: read rejected / disconnected reply / stopped worker / write failure | Read state снимается, выдаётся ошибка и retry; `Exported` возможен только после успешной atomic save completion (`:250-258, 570-580, 620-623`). |

`max_steps` хранится как `Option<u64>` во всём пути project → pending → runtime → inspector → project → save (`app.rs:75, 181-182, 310-312, 336-337, 418, 663-685`). None не превращается в default при render/apply/save; default 20_000 выбирается только при явном включении checkbox. Some(37) и Some(u64::MAX-1) сохраняются без преобразования DTO в f64. У `DragValue` установлен `clamp_existing_to_range(false)`, в том числе для length/dt: простой render не исправляет валидные загруженные значения за пределами drag range.

Это дополнительно сверено с установленным **egui 0.38.0** `widgets/drag_value.rs:464-519`: get конвертирует для presentation, но set на idle render вызывается только при изменении значения. Поэтому округлённое presentation большого u64 само по себе не переписывает исходный Option<u64>. Точность произвольного ручного редактирования integer через этот widget здесь не сертифицируется.

CSV scientific source прослежен до `session.rs:144-150`: RecordedRun содержит согласованные metadata, parameters и **все accepted retained samples** на command boundary; `worker.rs:188-192` читает его на единственном owner thread. UI передаёт именно run.samples в save_observations_csv. Plot хранит максимум 2000 received preview points и прямо исключён как export source (`plot_panel.rs:9-16, 157-162`); coalescing snapshot channel не обрезает archive. При продолжении run экспорт относится к processed ReadObservations boundary, не ко времени закрытия save dialog или окончания disk write.

Прочитанные UI regressions охватывают frames при незавершённом file task, Empty/error/cancel/disconnection, delayed Open ack, identity/None/Some round-trip, rejected initial energy, unavailable worker, failed save/retry и 13 full samples при stale UI snapshot с observation_count=1. Они не подменяются reviewer execution.

**Exact CSV shortcut PASS static:** `consume_exact_key` (`app.rs:746-759, 788-795`) проверяет pressed E event через `matches_exact(COMMAND|SHIFT)` и удаляет только matching events. Plain E, COMMAND+E и дополнительный Alt не экспортируют. Проверен фактический `egui 0.38.0/data/input/modifiers.rs:253-259, 300-327`: Shift/Alt должны совпадать, command/ctrl учитывают platform alias. Linux Ctrl+Shift+E имеет command=true; наличие ctrl alongside command не является лишним модификатором по этому контракту. Native keyboard execution не выполнялся.

## REC-04 — CLOSED: finite parameters и run metadata

Прежний reproduction с `schema.parameters[0].default_si = NaN/±Infinity` больше не достигает serde_json: `export.rs:36-48` проверяет `value_si.is_finite()` до `to_string` (`:49`). Следовательно успешная сериализация nonfinite parameter в JSON null через этот API устранена. ParameterSet по-прежнему может быть получен через Deserialize/default_parameters; exporter не полагается на ошибочное предположение о конструктивной validated-only гарантии типа.

`export.rs:22-35` отклоняет model_version=0, пустые/whitespace-only model_id/solver_id/solver_version/build_version и каждое из этих полей длиннее 512 bytes. Parameter IDs/units проверяются на trim-empty и длину >128 bytes, parameter count >256 отвергается до serialization. Для прежнего blank identity reproduction теперь возвращается Err. Новые source tests явно содержат NaN, +Infinity, -Infinity и каждую пустую identity; остальные края также проверены чтением предикатов.

**Ответственность generic boundary ограничена явно и приемлемо.** Документация (`:9-11`) требует от caller schema validation; generic API не получает ModelMetadata и не обещает определять правильную dimension/unit конкретной модели, completeness параметров или domain values. Runtime делает `metadata.validate_parameters` при new/update (`session.rs:89, 207-209`); core validator проверяет unknown/missing parameters, finite values, dimension/unit и declared min/max (`model.rs:118-160`). Built-in pendulum with_parameters также валидирует input. Project JSON validate использует тот же schema validator. Поэтому обычный runtime/UI путь имеет нужную проверку там, где schema доступна; API expansion для закрытия REC-04 не требуется.

Generic callers, передавшие самостоятельно сконструированный finite ParameterSet другой schema, нарушают документированное precondition; их schema correspondence этим PASS не подтверждается. Empty ParameterSet может быть корректным для parameterless model — exporter не придумывает schema.

## Generic resource/finite boundaries — проверенные пределы

- Export требует positive finite dt, nonempty samples, finite strictly increasing times и matching provenance (`export.rs:17-21, 56-65`). Каждая exported observation требует finite value, unique nonempty ID, nonempty unit, ID <=512 bytes, unit <=128 bytes; повторный ID во времени не может менять dimension/unit (`:66-87`). Label не сериализуется. Dimensions представлены фиксированным типом, не произвольным вложенным JSON.
- Ограничения metadata/parameter text теперь стоят **до** parameter serialization и field clones, устраняя прежний пример giant model_id allocation внутри exporter. Максимальные размеры индивидуальных сериализуемых fields ограничены. Предел returned CSV остаётся <=256 MiB: превышение после добавления row выдаёт Err (`:107-123`). CSV escaping удваивает quotes и сохраняет CR/LF/Unicode; scientific decimal values не заменяются display rounding.
- Это **не peak RSS ceiling**: output String capacity, bounded последняя row, JSON/CSV copies, schema map и уже созданный RecordedRun требуют дополнительной памяти. Preexisting input allocation и model callback allocation также вне этого counter. Проверка не выдумывает требование полного RSS там, где такого контракта нет.
- `save_observations_csv` полностью проверяет/кодирует input перед обращением к atomic saver (`:132-133`); invalid parameters/metadata/observations не открывают destination. Project JSON тоже валидируется перед save. Atomic saver использует exclusive create_new sibling, write/sync/drop перед rename и удаляет только свой temp при failure (`project/lib.rs:134-179`); original не удаляется заранее. Crash durability/parent fsync не обещаются.
- Project load читает через одну handle максимум 8 MiB + один detection byte (`project/lib.rs:184-199`); from_json имеет size check и default recursion guard. Retained runtime boundary проверен в REC-01 ниже. Эти ограничения относятся к своим buffers/accepted payload, а не ко всем allocations процесса.

## REC-05 — CLOSED: явный отказ вместо ложного zero slope

`analysis/lib.rs:178-187` до суммирования covariance проверяет каждую пару centered normalized coordinates: если оба множителя ненулевые, но произведение округлилось в ноль, возвращает **Err с covariance underflow**. Это прямо закрывает прежний случай:

```text
X=2^-600, d=2^-1000, Y=2^600, e=2^-200
x=[-X, X, 0, 0, -d, d]
y=[ 0, 0,-Y, Y, -e, e]
```

Exact means равны 0; independent Fraction OLS даёт `slope=1/(1+2^-800)`, rounded binary64 **1.0**, intercept=0. Единственные ненулевые normalized covariance factors — `±2^-400` и `±2^-800`; произведение `2^-1200` ниже f64 subnormal range. Reviewer Python повторно получил ненулевые factors `3.8725919148493183e-121`, `1.499696813895631e-241`, product=0 и guard=true. Новый source возвращает error **до** normalized_slope=0/rescale_slope, поэтому прежний successful `(slope,intercept,R²)=(0,0,0)` больше не является результатом этого path.

Независимые control inputs: ordinary noisy `[0,1,2,3]→[1,4,3,4]` (exact slope 4/5), true zero covariance `[-1,0,1]→[1,-2,1]` (slope=0) и extreme identity `[-1e308,1e308]→same` (slope=1) дали guard=false. Таким образом новый guard не запрещает сам факт точного нулевого covariance и не ломает прежний symmetric identity path. Constant-y handling остаётся до guard. Finite output/range checks сохранены (`:193-222`). Regression `fit_rejects_unresolved_scaled_covariance_instead_of_false_zero_slope` содержит точный прежний dataset и проверяет error message.

Алгоритм вправе явно отказаться от неразрешимого scaled продукта, даже если итоговый exact coefficient представим. PASS не означает, что guard обнаруживает каждую возможную потерю значимости/underflow в preprocessing или весь ill-conditioned f64 domain; это закрытие конкретного REC-05 без ложного обещания универсальной точности.

## REC-01 и REC-03 — closure предыдущего follow-up подтверждена

**REC-01 CLOSED, static.** Session source SHA совпадает с предыдущим follow-up. `validate_observation:384-394` проверяет accounted allocation capacities <=64 MiB **до** commit в update/configure/reset. Label с length=1/capacity>=65 MiB отклоняется. В reset initial state и observation подготовлены до изменения state/time/revision/generation/history; после принятого sample новый history пуст и bytes=0, так что повторный push не отклоняет этот sample по тому же budget. Step также проверяет candidate observation/budget до scientific state/history commit. Это закрывает capacity bypass и связанный failed-reset history loss; не ограничивает временные allocations внутри произвольного observe callback или все copies consumers.

**REC-03 CLOSED, source + повторная независимая арифметика.** Pendulum source SHA совпадает с follow-up. Energy amplitudes (`pendulum.rs:140-164`) алгебраически соответствуют `K=mL²ω²/2`, `U=2mgL sin²(theta/2)`, units J, zero at downward equilibrium. Для прежнего `m=1e200, L=1, g=9.80665, theta=omega=1e-200` reviewer получил `K=5.000000000000001e-201 J`, `U=4.9033250000000003e-200 J`, оба representable и ненулевые. `m=L=1, theta=1e-8` даёт `U=4.903325000000001e-16 J`. При `m=L=1, theta=1e-200` square underflows и source guard явно отклоняет результат; `[theta,omega]=[0,0]` остаётся допустимым zero energy. Все finite combinations и широкая energy accuracy этим закрытием не сертифицируются.

## Граница итогового PASS

Независимый review не нашёл оставшегося конкретного дефекта в запрошенных REC-01–05 reproductions и file workflow transitions. Ограничения evidence: static Rust reasoning и ограниченная независимая Python arithmetic/state reduction; execution 87 Rust tests сообщён интегратором. Native dialogs, desktop responsiveness measurements, filesystem failure injection, Windows/macOS execution, crash durability, full-process memory ceiling, все numerical scales, новые модели и общий product acceptance не проверялись. Эти ограничения не переоткрывают исправленные scoped findings.
