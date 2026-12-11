# Recovery: независимая проверка Agent 12/14

**Итог: FAIL в пределах перечисленных остаточных findings.** Исправления прежних PEND-01–04 и исходного воспроизведения failed parameter update подтверждаются чтением актуальных исходников и независимой арифметикой. Остаются обход retained-byte budget при reconfiguration, связанный с ним нетранзакционный failed reset, потеря более позднего UI draft при ack и underflow энергии при крайних разрешённых масштабах. Общая научная валидация приложения этим отчётом не объявляется.

## Объект и ограничения

- Owner/reviewer: независимый Agent 12/14; автор реализации и reviewer — разные роли.
- Исходники читались **из working tree интегратора** `/home/convulsive/Documents/Default Project`, HEAD `d3df57cdc0f1cb928d02fec5c8b926f25a31b1b3`. Исправления на момент чтения были незакоммиченными; UI-файлы также были untracked. HEAD сам по себе не идентифицирует проверенную версию.
- Единственный authored path: `.planning/reports/recovery-independent-review.md` в `/home/convulsive/.local/share/opencode/worktree/644c54/physica-review`, начальный detached HEAD `50985cbba2eef90cf486ec33bfdda94250590169`. Прежний `physics-review-pendulum.md` не изменялся.
- Зависимости проверки: актуальные pendulum/integrators/runtime, `app.rs` только lifecycle/configuration ack, `scene_view.rs`, `plot_panel.rs`; core contracts, architecture/numerical conventions, прежние scientific/code reports использованы как контекст.
- **Не проверялись:** `physica-analysis`, `physica-project`, CSV serialization/file export, новые модели. Во время чтения в `app.rs` появился CSV UI; его реализация в scope не включена. Под «export» ниже понимается только runtime `ReadObservations` / `RecordedRun`.
- Cargo, Rust builds/tests, installs, clippy, workspace formatting и запуск GUI **не выполнялись** по прямому заданию. Существование Rust assertions не означает их успешный запуск. Subagents не использовались.
- Независимые вычисления: Python 3.14.10, binary64 с 53-битной мантиссой, `decimal` с 80 десятичными знаками; Linux 7.3.6-47-omarchy/aarch64/glibc 2.43. Вычисленные траектории — **simulated**. Python не импортирует код проекта; сопоставление поведения Rust сделано статически.
- Acceptance: scoped verdict для каждого запрошенного исправления; concrete reproduction, severity и source для остаточных дефектов; один новый report и отдельный commit. STATE/tasks/NIGHTLY_REPORT не принадлежат этому reviewer и не изменялись; интеграции product code в данном task нет.

Контрольные SHA-256 исходников, снятые 2026-12-11 05:52:16 UTC. Неизменность numerical/runtime/scene/plot проверена относительно 05:49:18; в обновлённом `app.rs` повторно прочитаны command/configuration ack и inspector. Остальные добавления в app не получили нового review:

| Путь относительно main working tree | SHA-256 |
| --- | --- |
| `crates/physica-classical/src/pendulum.rs` | `16accf56cb2b7201ab555e6cef6ae70d233146728206220382d5555da948e698` |
| `crates/physica-integrators/src/lib.rs` | `f89ccc8890c981d506dac511b0927dcd1c2f32830ca5e3e104cfb47af2aa38ca` |
| `crates/physica-runtime/src/session.rs` | `0bdf25c57c8e63e18a2004e74e5d31a0fa276d9bb3bdc0f8addd217ad345e413` |
| `crates/physica-runtime/src/worker.rs` | `1448a6b9054a811125a71d8a70aefddc0abf3b786ea32ef4eb661db342146277` |
| `crates/physica-runtime/src/lib.rs` | `6c23b59af6e12fc872d3272623c7ab783c93baa791d3397fb1cfa152af526f50` |
| `crates/physica-ui/src/app.rs` | `0f90dc5d45cc6ac96e8e93ea3c5ea766752735ac36c2f70f9b9b864f5c3fece3` |
| `crates/physica-ui/src/scene_view.rs` | `c46be422c0b44f6a39ae3f36f7ee1f64dc8dc268f117139e4146eadc93b5c868` |
| `crates/physica-ui/src/plot_panel.rs` | `04a2243abc9af7aa9a5ce0fff08b4782c5d506acf89dcbc5397850b6a1323ccf` |

Номера строк ниже относятся к этим прочитанным версиям; main working tree продолжал меняться параллельно. Последующие версии требуют собственного recheck.

## Остаточные findings

### REC-01 — MEDIUM — reconfiguration обходит 64 MiB budget; последующий failed reset стирает историю

**Источник:** `crates/physica-runtime/src/session.rs:184-197, 212-229, 319-343, 347-398`.

`validate_observation` ограничивает число значений и **длины** строк. `observation_bytes` учитывает **capacity** вектора и строк. При new/step эти capacity проверяются через `check_observation_budget`, но `update_parameters` после `validate_observation` сразу устанавливает candidate, присваивает `retained_bytes = observation_bytes(&sample)` и возвращает `Ok`, не сравнивая с `MAX_RETAINED_BYTES`. `configure` наследует этот обход.

**Конкретное воспроизведение, выведенное из source, без запуска Rust:** обычный чистый one-state `OdeModel` с фиксированной schema, state `[0]`, derivative `[0]`, и dimensionless параметром `reserve` в `[0,1]`. `with_parameters` возвращает ту же schema и новое значение параметра. Его `observe` возвращает один finite dimensionless Observable `id="x", unit="1"`; label строится так:

```rust
let reserve = if self.parameters.get("reserve") == Some(1.0) {
    65 * 1024 * 1024
} else {
    1
};
let mut label = String::with_capacity(reserve);
label.push('x');
// Observable { id: "x".into(), label, value_si: state[0],
//              dimension: Dimension::DIMENSIONLESS, unit: "1".into() }
```

1. Создать session с `reserve=0`; сделать один шаг, сохранить snapshot/history.
2. Через `set_from_metadata` создать параметры `reserve=1` и вызвать `update_parameters` либо `configure`.
3. Возвращается `Ok`. Число значений равно 1, суммарная text length равна 3 bytes, но `snapshot.latest_sample.values[0].label.capacity() >= 68_157_440 > 67_108_864`. Исходный большой String остаётся в `latest_observation` через `Arc`; clone короткого label в `observations` не устраняет эту allocation.
4. Сохранить новый snapshot/history (одна initial row) и вызвать `reset` с этим же чистым model/parameter set. Candidate снова имеет большую capacity. `reset` меняет state/time/index/revision/generation, очищает observations и лишь затем вызывает fallible `push_observation`. Budget check возвращает `Err`; `observation_count` становится 0 вместо 1, generation/revision уже изменились, `latest_sample` остаётся прежним. History потеряна, хотя reset завершился ошибкой.

Это одно связанное воспроизведение, а не утверждение, что fixed built-in pendulum сам генерирует 65 MiB label. Для ordinary pendulum прежний mass-overflow parameter-update case теперь подготовлен до commit и исправлен. Дефект относится к публичному generic `OdeModel` boundary и заявленному retained-data budget; reserve может быть произвольно увеличен.

**Влияние:** успешная reconfiguration может удерживать output выше ceiling; следующий rejected reset нарушает соответствие history/latest/generation и теряет retained scientific output. Runtime API не объявляет предварительного доверенного ограничения capacity со стороны model.

**Предложение владельцу:** применить единый budget validator к candidate начальной строки до любого commit, используя budget нового пустого run, а не старой history. Сделать reset commit полностью infallible после подготовки candidate. При нормализации buffer capacity явно определить, относится ceiling к retained payload или к полному RSS. Проверить сохранение state/time/parameters/generation/history/latest на rejected reconfiguration/reset с oversized capacities. Само `observe` может временно выделять память до проверки; API не способен гарантировать общий RSS произвольного model.

### REC-02 — MEDIUM — ack более ранней конфигурации стирает более поздний UI draft

**Источник:** `crates/physica-ui/src/app.rs:105-131, 159-173, 376-413`.

`pending_configuration` хранит только request ID. Matching successful ack безусловно устанавливает `parameter_dirty=false`. Параметры и timestep доступны для редактирования, пока этот request pending; spinner их не блокирует. Не сохранены ни submitted values, ни revision draft.

**Воспроизведение допустимым порядком доставки:**

1. В inspector установить `length=2`, нажать Apply; queued ID=7, dirty=true, pending=7.
2. До обработки completion изменить `length=3`, не нажимая Apply; dirty остаётся true. Это pending draft, не состояние worker.
3. Доставить `CommandFinished { request_id: 7, result: Ok(()) }`. Текущий handler очищает pending **и** dirty, хотя `length=3` никогда не посылался.
4. На следующем полученном snapshot worker законно сообщает применённый `length=2`. Guard `!parameter_dirty && pending_configuration.is_none()` проходит; поле inspector перезаписывается с 3 на 2.

Порядок воспроизведён отдельно Python reduction ниже; это не запуск GUI/Rust и не утверждение о вероятности на обычной быстрой машине. Для детерминированного UI regression достаточно задержать consumption completion. Busy при попытке отправить более поздний draft тоже не защищает его от success предыдущего pending request.

**Влияние:** пользователь теряет неподтверждённое редактирование; исчезает Apply и появляется сообщение об успешном применении более ранней конфигурации. Request-ID correlation runtime работает, но её недостаточно для корректного dirty-state UI.

**Предложение владельцу:** хранить submitted draft revision/values вместе с request ID; очищать dirty только если draft с тех пор не менялся. Альтернативно явно блокировать редактирование/Apply на время pending. Проверить delayed success после новой правки, delayed failure, два outstanding configurations и Busy. Подтверждение применения относится к отправленному draft, а не к любым текущим полям.

### REC-03 — LOW — small-energy fix всё ещё теряет представимую энергию при крайне малом угле и большой массе

**Источник:** `crates/physica-classical/src/pendulum.rs:136-149, 207-210`.

Для ordinary scales замена `1-cos(theta)` на `2 sin²(theta/2)` устраняет прежнюю cancellation. Однако квадрат всё ещё вычисляется до масштабного множителя. При допустимых `m=1e200 kg`, `L=1 m`, `g=9.80665 m/s²`, `theta=1e-200 rad`, `omega=0`, `sin²(theta/2)` underflows в 0. Все исходные значения finite и проходят declared parameter constraints; energy check пропускает полученный ноль.

**Независимое воспроизведение:** binary64 выражение `1e200 * 9.80665 * (2 * sin(0.5e-200)**2)` даёт `0.0 J`. Decimal для точно представленных binary64 inputs и `U=mgL theta²/2 * (1+O(theta²))` даёт `4.90332499999999938757…e-200 J`, положительный представимый f64. Taylor remainder имеет относительный порядок `1e-400` и здесь не влияет на приведённые цифры. Состояние покоя даёт kinetic=0, поэтому `observe` возвращает `Ok` с U=E=0.

**Влияние и предел:** 100% relative error в этом крайнем принятом численном домене. Это не опровергает исправление прежнего `m=L=1, theta=1e-8` case и не является утверждением о физической применимости идеального маятника с такой массой. API не объявляет более узкий numerical scale domain.

**Предложение владельцу:** масштабировать произведение с учётом square underflow либо документировать/проверять поддерживаемый численный домен. Отдельно тестировать representable result с underflow-prone промежуточным квадратом. Не переносить PASS ordinary small-angle regression на весь finite f64 domain.

## Независимая научная проверка исправлений

Источники MIT и NIST повторно открыты 2026-12-11:

1. MIT, Russ Tedrake, *The Simple Pendulum*, equation of motion и orbit calculations: <https://underactuated.mit.edu/pend.html>.
2. NIST DLMF, AGM iteration и `K(k)=pi/(2 AGM(1,k'))`, 19.8.1/19.8.5: <https://dlmf.nist.gov/19.8#E1>, <https://dlmf.nist.gov/19.8#E5>.
3. Предел у сепаратрисы: NIST 19.12.1/19.12.3, ссылки и независимый decimal вывод в прежнем scientific report: <https://dlmf.nist.gov/19.12#E1>.
4. Таблица classical RK4: Driscoll & Braun, Definition 6.4.2, ссылка из прежнего report: <https://fncbook.com/rk/#rk4def>.

Независимый вывод остаётся прежним: `r=(L sin(theta), -L cos(theta))`, `tau_z=-mgL sin(theta)`, `I=mL²`; отсюда `theta'=omega`, `omega'=-(g/L)sin(theta)`. Угол положителен CCW от нижней вертикали в правой world frame. Энергия с нулём внизу — `E=mL² omega²/2 + 2mgL sin²(theta/2)`; размерность J=`kg m² s^-2`. Для release from rest при `0<a=|theta0|<pi`, `T=4 sqrt(L/g) K(sin(a/2))`, дополнительный модуль `k'=cos(a/2)>0`, T в секундах. При a=0 API возвращает предел малых колебаний; у постоянной траектории нет единственного основного периода. Предпосылки: point mass, massless rigid inextensible rod, fixed inertial pivot, uniform constant positive g, no damping/drive. Отношение g/L имеет размерность `s^-2`, omega — `s^-1`.

`pendulum.rs:70-86` теперь проверяет исходный угол до trig, передаёт положительный complement напрямую и проверяет finite/positive period. `period_scale` (`:265-278`) считает `sqrt(L)/sqrt(g)`. Это исправляет конкретные прежние domain/complement/ratio cases. Независимые результаты:

| Вход / проверка | Результат Python арифметики актуальной формулы | Gate |
| --- | --- | --- |
| `a=±pi, ±4, 2pi, 7` | period query reject исходного угла; ODE finite angles остаются допустимы | PASS, static + arithmetic |
| `a=1, L=1, g=9.80665` | `T≈2.139502939337562 s`; independent 80-digit series `2.1395029393375617887264558752647184799007300955075199616752346306487238921380549` | PASS, этот reference case |
| `a=pi-1e-7` | `23.244075061513588 s`; abs error против decimal complement ≈`1.40e-15 s` | PASS, проверенный near-pi case |
| `a=pi-2e-8` | `25.299842017006466 s`; abs error ≈`1.47e-15 s` | PASS, прежний rejected case |
| `a=pi-1e-8` | `26.185212646029616 s`; abs error ≈`3.86e-17 s` | PASS, прежний rejected case |
| `a=nextafter(binary64 pi,0)` | `47.49892731210373 s`; abs error ≈`5.32e-15 s` | PASS, проверенный ближайший допустимый float |
| `L=1e200, g=1e-200, a=1` | `6.699975664370452e200 s`, positive finite | PASS, прежний ratio-overflow case |
| `L=1e-200, g=1e200, a=1` | `6.699975664370454e-200 s`, positive finite | PASS, прежний ratio-underflow case |
| `L=MAX, g=MIN_POSITIVE` | range error вместо `Ok(infinity)` | PASS, source + arithmetic |
| `m=L=1, theta=1e-8` | `U≈4.903325000000001e-16 J`; relative error против decimal порядка `1e-16` | PASS, прежний PEND-05 reproduction |
| Все finite energy scales | REC-03 | FAIL для общего relative-accuracy claim |

### Fixed-endpoint convergence

В `pendulum.rs:404-432` появился отдельный тест state в фиксированном `t=T/4`, с N=16,32,64 и отношениями ошибок в `[14,18)`. Это разрешает именно недостаточность прежнего двухшагового event-test как доказательства порядка: время crossing не используется для state-refinement comparison. Из закона энергии точные quarter-period значения: `theta=0`, `omega=-2 sqrt(g/L) sin(1/2)`.

Независимый RK4, истинный T из 80-digit series, simulated initial state `[1,0]`, L=1, g=9.80665:

| N | `abs(theta(T/4))`, rad | Отношение предыдущей ошибки к текущей |
| ---: | ---: | ---: |
| 8 | `1.8094448189037715e-5` | — |
| 16 | `1.11974497418732e-6` | `16.1594` |
| 32 | `6.944855435175867e-8` | `16.1234` |
| 64 | `4.320934471335747e-9` | `16.0726` |
| 128 | `2.6940194866598155e-10` | `16.0390` |

**PASS, ограниченный finite-horizon theta case:** данные согласуются с четвёртым порядком при сгущении. Это не запуск Rust assertion, не all-model convergence, не гарантия long-time accuracy и не отдельная сертификация порядка для omega.

`interpolated_period_regression_at_one_radian` (`:324-338`) теперь назван regression. Его event interpolation остаётся линейной; фазозависимая `O(h³)` ошибка crossing у `theta=0`, выведенная в прежнем report, не исчезает. Этот тест годится для выбранного smoke/regression-case. Продуктовый бюджет `5e-5 s`, все amplitudes/horizons и точная консервация энергии — **NOT ASSESSED**, не PASS. Непрерывный ideal pendulum аналитически сохраняет E; classical RK4 в общем случае не сохраняет E точно и не симплектичен, что корректно отмечено в integrator docs.

### RK4 stage times

`physica-integrators/src/lib.rs:53-67` вычисляет middle/end times и валидирует их **до первой derivative call**. Для `time=MAX, dt=MAX` middle/end overflow и возвращается error; для `time=1e100, dt=.01` endpoint не продвигается и возвращается error. Таблица стадий/weights осталась classical RK4 (`:76-103`). **PASS статически для прежнего non-finite stage-time finding.** Модель не получает infinity через этот путь; broader nonautonomous accuracy и runtime execution здесь не сертифицированы.

## Runtime, snapshot UI и границы PASS

| Проверка | Gate и доказательство |
| --- | --- |
| Failed ordinary pendulum update/configure, прежний `bob_mass=MAX` | **PASS static**: `session.rs:200-214` готовит/валидирует model, state и initial observation до установки session fields; overflow energy возвращает error до commit. В configure dt/max проверены до update (`:232-254`). Source test сравнивает state/parameters/time/revision/generation/metadata/history; не запускался. |
| Observation failure после candidate шага | **PASS static, scientific state/history**: `:298-307` делает observe и budget check до изменения state/time/index/revision. Повторный push check видит те же rows/bytes и неизменный owned sample. Это не обещание неизменности lifecycle при любом Err: row-limit ветка намеренно вызывает `fail`, а timer error worker тоже ставит Failed. |
| Reset при обычном model observation error | **PASS static**: initial state/observation validation выполняется до commit (`:184-187`). **FAIL для общего reset transaction** при budget rejection: REC-01. |
| Generation и coalesced reset | **PASS static**: successful reset/update увеличивает generation, snapshot её передаёт; plot/scene сравнивают её независимо от t/revision/parameter equality. Например, UI видит gen0/t=.5, затем уже gen1/t=1 после reset+steps — старый preview очищается, даже если t=0 snapshot пропущен. Counter exhaustion `u64::MAX` данным scope не проверялся. |
| Snapshot copying | **PASS static**: state/latest/model/parameters хранятся в Arc и snapshot клонирует Arc (`:257-271`), idle publishes не deep-copy state/latest. History отдельно owned; clone последнего sample при **принятии** observation остаётся. Полный RSS ceiling не обещается. |
| Retained rows/bytes/values/text/state | **PARTIAL / FAIL для универсального boundary**: new и step проверяют 100000 rows, 256 values, 16KiB logical text, 64MiB accounted payload и 4096 state variables. Reconfiguration capacity bypass — REC-01. Metadata/model memory, live snapshots у caller и clones RecordedRun не входят в stated payload counter. |
| Request identity и rejected Start | **PASS static, worker active**: queued command получает ID, Busy/Closed явно возвращаются; `apply_command` выдаёт result, `CommandFinished` несёт тот же ID (`worker.rs:59-65, 143-151, 170-193`). Start на Completed/Failed теперь Err (`session.rs:158-166`). UI сообщает result, а не считает enqueue завершением; dirty-draft defect — REC-02. |
| ReadObservations / runtime output extraction | **PASS static, content/consistency at processed command boundary**: `RecordedRun` копирует session generation, metadata, accepted parameters и **все** retained samples (`session.rs:144-150`); `worker.rs:188-192` обрабатывает запрос на единственном owner thread, reply try_send не ждёт full/disconnected receiver. Никаких UI preview rows для этого не используется. Test execution, large-copy latency, CSV и disk durability не оценивались. |
| Shutdown при full event/snapshot/command queue | **PASS static для отсутствия ожидания consumer в этих каналах**: отдельный shutdown channel, priority receive в worker и reliable-event select; snapshot/reply send неблокирующие; Drop вызывает shutdown+join (`worker.rs:79-91, 143-167, 244-273`). Произвольный зависший model callback и время клонирования большого run не прерываются; wall-clock upper bound не доказан. При shutdown queued requests могут остаться без completion, поэтому PASS корреляции выше относится к обработанным requests до завершения worker. |
| Scene boundary/sign/finite geometry | **PASS static**: `SceneView::ui` принимает только `Option<&SimulationSnapshot>`; model/stepper не вызываются production scene code. `(L sin(theta),-L cos(theta))` — отображение данного state в геометрию, а не интегрирование. Проверены model/version/units/dimensions/state finite; world-y переворачивается только screen transform. Pan/zoom меняют camera, не model. Trail ограничен 512 received points, помечен coalesced preview, очищается по generation (`scene_view.rs:209-260, 515-600`). |
| Plot boundary/units/provenance | **PASS static**: читает только latest ObservationSample, simulation timestamps и finite rad/J с соответствующими dimensions и simulated provenance. Не вычисляет E/theta, не восстанавливает пропущенные observations; 2000 points/series, повторная revision не дописывается; generation reset предшествует revision dedup (`plot_panel.rs:78-161`). Это preview, не scientific archive. |

### Пробелы verification, не новые product findings

- `worker.rs:226-240`, `shutdown_interrupts_full_event_queue`: 100 вызовов `try_command` игнорируют Busy. При допустимом расписании worker ещё не исполняется во время отправки, проходят только 32 enqueue, остальные Busy; затем shutdown получает priority до заполнения events. Поэтому тест может завершиться, ни разу не создав full event queue. Структура shutdown статически выглядит корректной, но имя теста сильнее гарантированного stress-сценария. Для независимой динамической проверки нужен handshake/подтверждение достигнутой fullness, затем shutdown.
- Нет execution evidence для oversize-capacity reconfiguration/reset, post-step observation failure, export reply full/disconnected, и delayed-ack draft race. Source tests на generation/state Arc полезны, но не заменяют эти сценарии.
- Продуктовый error budget периода/энергии, продолжительные траектории, межплатформенная bitwise replay, полная память процесса, UI interaction/render appearance и выполнение Rust checks — **NOT ASSESSED**.
- Новые уравнения или функции analysis/project этим report не одобряются; их отдельные owners/reviewers сохраняют свой scope.

## Воспроизводимая независимая арифметика

Команда ниже только считает и печатает; не создаёт файлов, не вызывает Cargo, не требует дополнительных пакетов. `period` — арифметическое сопоставление актуальной source formula; decimal Taylor/series — независимый reference. Для точного near-pi reference используется decimal complement из точно представленного binary64 angle, не округлённый `sin(a/2)`.

```sh
python3 - <<'PY'
import math, platform, sys
from decimal import Decimal as D, localcontext
print(sys.version, platform.platform(), sys.float_info.mant_dig)

def agm(kp):
    a, b = 1., kp
    for _ in range(64):
        na, nb = (a+b)/2, math.sqrt(a*b)
        if abs(na-nb) <= 4*sys.float_info.epsilon*na:
            return math.pi/(2*na)
        a, b = na, nb
    raise ArithmeticError('AGM')

def period(a, L=1., g=9.80665):
    if abs(a) >= math.pi:
        return 'Err(domain)'
    t = 4*(math.sqrt(L)/math.sqrt(g))*agm(math.cos(abs(a)/2))
    return t if math.isfinite(t) and t > 0 else 'Err(range)'

with localcontext() as ctx:
    ctx.prec = 80
    def atan(x):
        term = total = x
        n = 1
        while True:
            term *= -x*x
            nxt = total + term/D(2*n+1)
            if nxt == total: return total
            total, n = nxt, n+1
    pi = 16*atan(D(1)/5) - 4*atan(D(1)/239)

    def trig(x, cosine=False):
        term = total = D(1) if cosine else x
        n = 1
        while True:
            denom = D(2*n-1)*D(2*n) if cosine else D(2*n)*D(2*n+1)
            term *= -x*x/denom
            nxt = total + term
            if nxt == total: return total
            total, n = nxt, n+1

    def ref_k(kp):
        a, b = D(1), kp
        for _ in range(100):
            na, nb = (a+b)/2, (a*b).sqrt()
            if abs(na-nb) < D('1e-75')*na: return pi/(2*na)
            a, b = na, nb
        raise ArithmeticError('decimal AGM')

    def series_k(k):
        term = total = D(1)
        n = 1
        while True:
            term *= (D(2*n-1)/D(2*n))**2*k*k
            nxt = total + term
            if nxt == total: return pi*total/2
            total, n = nxt, n+1

    exact_T = 4*(D(1)/D('9.80665')).sqrt()*series_k(trig(D('.5')))
    print('reference T', exact_T)
    for angle in [0., 1., -1., math.pi, -math.pi,
                  math.nextafter(math.pi, 0.), math.pi-1e-7,
                  math.pi-2e-8, math.pi-1e-8, math.pi-1e-12,
                  4., -4., 2*math.pi, 7.]:
        result = period(angle)
        error = None
        if isinstance(result, float):
            ref = 4*(D(1)/D('9.80665')).sqrt()*ref_k(
                trig(D.from_float(abs(angle))/2, True))
            error = float(abs(D.from_float(result)-ref))
        print('period', repr(angle), result, 'absolute error', error)

    for L, g in [(1e200, 1e-200), (1e-200, 1e200),
                 (sys.float_info.max, sys.float_info.min),
                 (sys.float_info.min, sys.float_info.max)]:
        print('scale', L, g, period(1., L, g))

    for mass, angle in [(1., 1e-8), (1e200, 1e-200)]:
        result = mass*9.80665*(2*math.sin(angle/2)**2)
        ref = 2*D.from_float(mass)*D.from_float(9.80665)*trig(
            D.from_float(angle)/2)**2
        print('energy', mass, angle, result, ref)

    def rhs(y): return y[1], -9.80665*math.sin(y[0])
    def step(y, h):
        k1 = rhs(y)
        k2 = rhs([y[j]+h*k1[j]/2 for j in range(2)])
        k3 = rhs([y[j]+h*k2[j]/2 for j in range(2)])
        k4 = rhs([y[j]+h*k3[j] for j in range(2)])
        return [y[j]+h*(k1[j]+2*k2[j]+2*k3[j]+k4[j])/6 for j in range(2)]
    previous = None
    for n in [8, 16, 32, 64, 128]:
        h, y = float(exact_T)/(4*n), [1., 0.]
        for _ in range(n): y = step(y, h)
        error = abs(y[0])
        print('fixed endpoint', n, error,
              None if previous is None else previous/error)
        previous = error

for t, h in [(sys.float_info.max, sys.float_info.max), (1e100, .01)]:
    mid, end = t+.5*h, t+h
    print('stage times', mid, end,
          'accepted', math.isfinite(mid) and math.isfinite(end) and end > t)

# Deterministic reduction of app.rs draft/ack/snapshot assignments.
draft, dirty, pending = 2., True, 7
draft, dirty = 3., True
request_id, ok = 7, True
if pending == request_id:
    pending = None
    if ok: dirty = False
if not dirty and pending is None: draft = 2.  # accepted worker snapshot
print('later draft after older ack+snapshot', draft, dirty, pending)
PY
```

Embedded Python скрипт извлечён из этого report и выполнен reviewer повторно; результаты совпали с приведёнными таблицами. Последняя строка печатает `2.0 False None`: более поздний draft=3 потерян. Это reduction конкретных присваиваний, а не имитация выполнения всего приложения.

Integration owner может принять исправленные scoped gates, назначить владельцев REC-01/02/03 и выполнить обязательные Rust checks отдельно. Reviewer product code не изменял.
