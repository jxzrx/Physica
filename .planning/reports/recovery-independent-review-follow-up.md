# Recovery follow-up: независимый Agent 12/14

**Итог:** REC-01 и REC-03 закрыты для их конкретных воспроизведений по актуальному source и независимой арифметике. REC-02 остаётся **PENDING**, без ожидания ещё не интегрированного UI исправления. Расширенная проверка выявила **MEDIUM** в валидации CSV parameters/run metadata и **LOW** в крайнем численном случае OLS. Общий gate остаётся **FAIL в пределах этих findings**, а не утверждение о неработоспособности обычного pendulum scenario.

## Scope, ownership, evidence

- Reviewer — независимый Agent 12/14, не автор реализации. Единственный новый owned path: `.planning/reports/recovery-independent-review-follow-up.md` в `/home/convulsive/.local/share/opencode/worktree/644c54/physica-review`. Старые reports и product code не изменяются.
- Прочитан **актуальный main working tree** `/home/convulsive/Documents/Default Project`, HEAD `cbe6886591eac9925c8dc04dfd605d0d64ea5327`, плюс незакоммиченные corrections pendulum/session/worker. Это не review старых файлов в reviewer worktree.
- Analysis bytes совпадают с `4cadc7079a911652d57022cdfc5e15bc73e499aa:crates/physica-analysis/src/lib.rs` (сравнены через `git show`, без Cargo); в main они интегрированы в cbe6886. Project/lib.rs и export.rs прочитаны полностью, включая tests.
- Прочитаны актуальные AGENTS, core model/observation contracts, TEST_STRATEGY, предыдущие scientific/code/recovery reports. Source snippets ниже — воспроизведения/контрактные предложения, не implementation edits.
- Cargo, builds, installs, Rust tests/clippy/formatter, GUI, platform file-save execution **не запускались**. Статическое наличие теста не называется его прохождением. Python 3.14.10/binary64, `math.fma`, `Fraction` и стандартный CSV parser использованы независимо. Численные примеры — **simulated**, не экспериментальные данные.
- UI worktree `/tmp/opencode/physica-ui-file-workflow` не ревьюился: пользователь сообщил, что REC-02 ещё исправляется там. В main на момент проверки handler всё ещё очищал dirty по matching successful request ID; REC-02 не закрывается и не переоценивается по незавершённому task.
- Новые модели, весь application file workflow, crash durability, полный RSS, межплатформенное выполнение и общий accuracy/error budget не входят в PASS. STATE/tasks/NIGHTLY_REPORT принадлежат интегратору; reviewer не интегрирует product code.

SHA-256 прочитанного source, повторная сверка 2026-12-11 06:00:15 UTC:

| Файл относительно main | SHA-256 |
| --- | --- |
| `crates/physica-classical/src/pendulum.rs` | `f34e2dc735fbf8483234906a5a7e95bb4b341f4b0959ce82a67003a748de64d7` |
| `crates/physica-runtime/src/session.rs` | `037a97046cef16d51c928339dd76529ad77302aca41902174e3f39d5908366ec` |
| `crates/physica-runtime/src/worker.rs` | `020c74e91b5496638f05076ac58860985a5409c9cf72474a77303f48a846e8bf` |
| `crates/physica-analysis/src/lib.rs` | `21292976810156454dd6b583e2aba6e7e817a1912796871ee0bfe11533a9a898` |
| `crates/physica-project/src/lib.rs` | `3f5bac2a2196aaa75d118a3db2a44e24a756da3f2dbc0f567b34a82d0c05295a` |
| `crates/physica-project/src/export.rs` | `50483c64052d4f6f7171982e1fac9a0b5985c1d21595613b372fd1dfc4e105bb` |

Номера строк относятся к этим версиям. Main меняется параллельно; последующие версии данным report автоматически не покрываются.

## Повторная проверка recovery corrections

### REC-01 — CLOSED, static для прежнего oversized-capacity reproduction

`session.rs:384-394` теперь проверяет `observation_bytes(&sample) <= MAX_RETAINED_BYTES` внутри `validate_observation`. Это покрывает capacity вектора/строк, а не только logical text length. New вызывает его до возврата session; reset (`:184-197`) — до любых изменений session; update/configure (`:200-254`) — до установки candidate.

Для прежнего label с logical length 1 и capacity >=65 MiB валидатор теперь возвращает Err до изменения state/time/revision/generation/parameters/history/latest. После успешного candidate validation reset очищает rows и retained_bytes, поэтому его последующий push не может отклонить **этот же** sample по byte ceiling: sample уже <=64 MiB, текущие rows=0, bytes=0. Это source reasoning для конкретного budget path, не обещание восстановления после OOM/panic произвольного model callback.

Новый regression `oversized_capacity_reconfiguration_and_reset_are_transactional` (`:471-543`) действительно создаёт oversized String capacity, проверяет rejected update/reset/step и сравнивает generation/revision/time/state/latest/history. Тест **не запускался**. Проверка параметров именно этим новым тестом не утверждается: он передаёт те же параметры, а порядок candidate commit проверен отдельно чтением кода.

Прежняя универсальная оценка RSS по-прежнему не следует из payload counter: model callback может выделять временную память до проверки, metadata и copies у consumers имеют свои allocations. REC-01 закрывается в отношении конкретного bypass/transactionality, не как сертификат общего memory safety budget процесса.

### REC-03 — CLOSED, exact case + source; весь finite f64 domain не заявляется

`pendulum.rs:140-164` считает `K=(sqrt(m)L omega/sqrt(2))²` и `U=(sqrt(2)sqrt(m)sin(theta/2)sqrt(g)sqrt(L))²`. Это алгебраически эквивалентно energy ideal pendulum, с units sqrt(J) до square и J после square. Нуль энергии/знак угла не изменены.

Независимая арифметика для прежнего `m=1e200, L=1, g=9.80665, theta=1e-200` даёт `U=4.9033250000000003e-200 J`; exact-binary64-input Decimal/Taylor reference из предыдущего report — `4.90332499999999938757…e-200 J`. Для `omega=1e-200` получено `K=5.000000000000001e-201 J`. Оба положительны и представимы; прежний silent zero больше не воспроизводится. При `m=L=1, theta=1e-8, omega=0` остаётся `U≈4.903325000000001e-16 J`; при `[0,0]` допустимы K=U=0.

При `m=L=1, theta=1e-200, omega=0` U находится ниже f64 range: square даёт 0, ненулевой вычисленный sin(theta/2) делает underflow guard истинным и source возвращает явную ошибку. Новый тест (`:417-435`) охватывает representable tiny-angle/tiny-velocity case с большой массой; **не запускался**. Все комбинации intermediate overflow/underflow, точность около subnormal boundaries и широкая область численных масштабов — **NOT ASSESSED**; пользователь не заявляет поддержку всего f64 domain.

### Worker backpressure regression — исходный пробел частично снят, static

`worker.rs:257-286` теперь дожидается `events.len()==32` с deadline/assertion, затем enqueues ещё одну Pause и инициирует shutdown. Прежнее расписание «ни одного события до shutdown» больше не может пройти assertion. Очередь events действительно полна при вызове shutdown; snapshot publication и shutdown-select остаются неблокирующими относительно consumer.

**PASS static для установления полной очереди.** Выполнение теста и latency не оценивались. Небольшой предел теста сохраняется: нет handshake, подтверждающего, что worker уже применил дополнительную Pause и вошёл в `send_reliable_event`. Shutdown может выиграть select до чтения этой команды. Поэтому test не доказывает каждое расписание прерывания уже ожидающего sender; по source независимый shutdown receive внутри reliable-send select присутствует (`:213-224`). Это verification limitation, не найденный shutdown deadlock.

## Новые findings

### REC-04 — MEDIUM — CSV принимает invalid parameters и неполную run metadata

**Источник:** `physica-project/src/export.rs:14-23, 60-74`; `physica-core/src/model.rs:163-178`; locked `serde_json 1.0.157`, `src/ser.rs:169-174`.

Export проверяет finite positive dt и samples, но непосредственно сериализует `ParameterSet`, не проверяя finite parameter values. Тип не обеспечивает эту проверку конструктивно: кроме validated constructors, он имеет `Default`, `Deserialize` и `ModelMetadata::default_parameters`, который копирует открыто изменяемые `default_si` без validation. Serde_json сериализует NaN/±infinity как **`null`**, без ошибки. Проверено чтением фактического locked serializer из local registry; Rust не запускался.

**Конкретное source reproduction:** создать ordinary pendulum, корректные RunMetadata и одну его finite observation. Копию `model.metadata()` изменить: `schema.parameters[0].default_si = f64::NAN`; получить `bad = schema.default_parameters()`. Вызов исходного `model.metadata().validate_parameters(&bad)` возвращает Err. Однако `observations_csv(&run_metadata, &bad, &samples)` проходит все имеющиеся checks и возвращает Ok: после CSV-unescape в `parameters_json` будет `"length":{"value_si":null,...}`. Подмена в той же строке на `f64::INFINITY` даёт такой же null. Результат выглядит как успешный scientific export и уже не восстанавливает numerical parameter.

Отдельный простой metadata case: при тех же корректных samples/parameters установить `run_metadata.model_id`, `solver_id`, `solver_version`, `build_version` в пустые строки. Export тоже возвращает Ok, повторяя эти пустые поля во всех rows. Положительный dt и simulated provenance не восстанавливают отсутствующие model/solver identity. Arbitrary mismatched parameter dimension/unit из Deserialize тоже просто перепечатывается: exporter не получает ModelMetadata и не способен подтвердить schema correspondence. Для этого последнего случая gate — **NOT VALIDATED**, а не утверждение, что generic exporter знает единицы каждого возможного model.

**Влияние:** публичная export boundary может сохранить invalid/missing reproducibility metadata с успехом. Built-in runtime сейчас создаёт validated parameters и непустые идентификаторы; конкретный обычный UI путь этим воспроизведением не объявляется сломанным.

**Предложение владельцу:** до serialization проверять хотя бы finite parameter values, непустые parameter keys/units и требуемые run identity strings. Полную проверку schema выполнить на границе, где доступна ModelMetadata, либо выразить validated export input отдельным одобренным контрактом. Не считать успешную JSON serialization finite validation. Добавить rejected-NaN/Infinity-parameters и empty-run-identity cases с проверкой сохранения destination на ошибке. Проверка schema потребует решения владельца shared API; reviewer API не менял.

### REC-05 — LOW — normalized covariance underflow возвращает slope=0 при представимом reference slope≈1

**Источник:** `physica-analysis/src/lib.rs:178-191, 201-209, 278-281`.

Scale recombination предотвращает overflow/underflow отношения `y_scale/x_scale`, пока `normalized_slope` ненулевой. Но произведения centered normalized coordinates могут обнулиться раньше вычисления covariance; `normalized_slope==0` затем трактуется как точный zero covariance и возвращается без range error.

**Точные входы в степенях двойки** (все finite, representable, commensurate внутри каждого axis):

```text
X=2^-600; d=2^-1000; Y=2^600; e=2^-200
x=[-X, X, 0, 0, -d, d]
y=[ 0, 0,-Y, Y, -e, e]
```

Оба exact means равны 0. По независимой OLS формуле NIST:

`slope = (2*d*e)/(2*X²+2*d²) = 1/(1+2^-800)`, что округляется в f64 к **1.0**; intercept=0. `Fraction.from_float` считает этот reference без intermediate underflow.

В source normalization `x_scale=X`, `y_scale=Y`; единственные ненулевые covariance terms равны `(±2^-400)*(±2^-800)=2^-1200` и underflow в 0. Обе normalized variances resolvable (около 2), checks их принимают. Python reduction тех же операций с Neumaier sum и fma даёт `(slope,intercept,R²)=(0,0,0)`. Nonzero-coefficient range check видит normalized_slope=0 и не отклоняет результат. R²≈0 здесь ожидаем и не является самостоятельной ошибкой: истинный R² меньше f64 range.

**Предел severity:** крайне большой dynamic range и практически неразрешимая correlation, не ordinary regression dataset. Это конкретный residual numerical case, а не обещание all-f64 correctness со стороны автора. Но финальный slope представим, функция возвращает успешный иной коэффициент, и текущий detected-underflow check его не замечает.

**Предложение владельцу:** либо выявлять неразрешимую normalized covariance и возвращать явную ошибку/статус, либо документировать поддерживаемое условие на scaled covariance. При расширении метода независимый reference строить из exact binary inputs. Reviewer не требует выдачи физически достоверного slope из произвольных ill-conditioned данных и не назначает универсального допуска.

## Analysis: scoped positive evidence

Источник equations: [NIST/SEMATECH, Least Squares §4.4.3.1](https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm), повторно открыт 2026-12-11. DFT convention сверена с формулой `sum_j y_j exp(-2pi i j k/N)` и указанной source-документацией rustfft; независимый direct DFT выполнен в Python, rustfft не запускался.

| Claim | Gate / evidence |
| --- | --- |
| Series dimension и provenance больше не теряются | **PASS static**, `analysis/lib.rs:14-23, 79-104`: результат содержит dimension/provenance, проверяет их постоянство, как и unit. Прежнее воспроизведение same unit `m`, different dimension LENGTH/TIME теперь Err. |
| Duplicate IDs, missing requested value, finite selected values, increasing finite times | **PASS static**, `:33-78`: duplicate любого ID внутри sample отвергается, times проверяются сравнением без overflowing subtraction. Negative/irregular times документированно допускаются; extraction не заявляет uniform sampling. Unselected nonfinite values не проверяются, что соответствует documented selected-value scope. |
| OLS equation, units, ordinary reference | **PASS math + arithmetic reduction**: `slope=Sxy/Sxx`, intercept=`mean_y-slope*mean_x`, R²=`1-SSE/SST`; slope units y/x, intercept units y, R² dimensionless. Для `x=[0,1,2,3], y=[1,4,3,4]` exact Fraction reference `(4/5,9/5,8/15)`, reduction source `(0.7999999999999999,1.8,0.5333333333333332)`. |
| Прежний fit `[-1e308,1e308]` identity | **PASS arithmetic/source**, reduction даёт `(1,0,1)`; normalized sums не переполняются. Constant x rejects, constant y возвращает `(0,y,1)` по явному соглашению; это не статистическая сертификация. REC-05 ограничивает broad extreme claim. |
| Finite fit outputs | **PASS static for explicit return checks**, `:201-213`; range checks для slope/intercept/R² присутствуют. Finite не означает accurate: REC-05 возвращает finite ошибочный slope. |
| FFT normalization и dimensions | **PASS математически** для документированного `abs(X[k])/N`: units magnitude совпадают с input, frequency Hz, нет one-sided doubling, window/detrending/PSD. Bin-centered sine amplitude A даёт A/2; DC и even-N Nyquist A. Caller обязан установить uniform sampling/aliasing. |
| Direct DFT exact cases | **PASS independent reference arithmetic**, не Rust execution: n=4 `[1,-2,3,-4]` даёт magnitudes `[0.5,sqrt(0.5),2.5]`; n=5 `[2,-1,4,0.5,-3]` даёт `[0.5,0.9788079714377312,1.3935332629865547]`. Weighted real-signal Parseval residual 0 и ≈`8.9e-16` соответственно. В source tests эти conventions/odd-even cases проверяются (`:616-655`), выполнение NOT ASSESSED. |
| Прежний overflowing FFT frequency | **PASS static + arithmetic**, `:353-362`: `MAX*(2/4)=8.988465674311579e307 Hz`, finite; порядок `k*MAX` убран. Positive frequency rounded to zero и nonfinite outputs отклоняются. Scaling предотвращает прежнее simple DC sum overflow; общая relative spectral accuracy при смешанных масштабах не сертифицирована. |

## Project/CSV: scoped positive evidence и ограничения

| Claim | Gate / evidence |
| --- | --- |
| Invalid DTO / unknown/future schema | **PASS static**, `project/lib.rs:20-107`: deny_unknown_fields, schema=1/format/model identity, positive finite dt/max, enum provenance restricted to simulated, metadata parameter validation с finite/dimension/unit/range checks. Это authoring project, не checkpoint. |
| File load bound | **PASS static**, `:184-199`: одна open handle, `take(MAX_PROJECT_BYTES+1)` до read; прежняя stat/read race удалена. JSON byte limit и default serde recursion guard остаются. Это предел прочитанных bytes, не точный allocator/RSS bound. |
| Existing temp/symlink collision | **PASS static**, `:134-179`: exclusive create_new, retry AlreadyExists, только собственный successfully created path используется для cleanup, temp handle закрывается перед rename. Прежнее predictable-name truncation reproduction теперь не выполняется по этому path. Concurrent saves имеют разные успешно созданные siblings. |
| Replace / failure preservation | **PASS static, обычная filesystem semantics**: validation/write/sync precede rename, destination предварительно не удаляется. Tests source охватывают overwrite twice, collision/symlink, concurrent reads, failed rename и original preservation; они не запускались. Parent fsync/crash durability отсутствуют и не обещаются. |
| Коррекция прежнего review о Windows | **Предыдущее утверждение «std::fs::rename не заменяет существующий файл на Windows» неверно и отозвано.** [Официальная Rust 1.100.1 документация](https://doc.rust-lang.org/std/fs/fn.rename.html), открытая reviewer, прямо описывает replacement; Windows использует MoveFileExW/fallback SetFileInformationByHandle. Нет основания сохранять прежний platform finding. Реальный Windows filesystem execution здесь NOT ASSESSED. Старый report оставлен неизменным как исторический. |
| CSV scientific source / metadata preservation для valid input | **PASS static**, `export.rs:9-91`: long form по каждой observable, сохраняет SI value, dimension, unit, provenance, run/model/solver metadata и parameters JSON. Runtime источник — retained RecordedRun, не coalesced preview. Samples проверяются на finite increasing time и matching provenance; per-sample duplicate IDs и changing unit/dimension одного ID отклоняются. Полнота model schema/parameters metadata — REC-04. |
| CSV quotes/comma/CR/LF/Unicode | **PASS static + independent parser for exact cases**, `:75-83`: все поля quoted, `"` удваивается, records завершаются CRLF. Независимый Python `csv.reader(...,strict=True)` восстановил 13 исходных полей, включая comma, embedded quote, CRLF/LF, θ и вложенный parameters JSON. JSON после unescape парсится. Простое `text.lines().count()` из source test не является универсальным счётчиком CSV rows при multiline fields. |
| CSV returned size limit | **PASS static only for returned encoded bytes <=256 MiB**, `:84-91`: header мал, после каждой row over-limit возвращается Err. Scientific export с большим количеством rows может отказать явно; destination ещё не открыт, так как save вызывается после полного encoding (`:94-102`). |

**CSV memory limit — не RSS ceiling.** Проверка размера стоит **после** serialization parameters, clone всех fields, quote escaping и append всей row. У public API нет bound на размер `RunMetadata.model_id` или parameter text. Например, `model_id="x".repeat(256*1024*1024+1)` с одной корректной observation будет полностью клонирован и добавлен в output прежде, чем exporter вернёт Err; фактическая allocation до проверки уже больше encoded-output ceiling. Этот сценарий не запускался и не выделял сотни MiB reviewer memory; порядок операций и нижняя граница длины следуют из source. Даже для небольших полей String capacity/transient clones и retained-run copy не входят в 256 MiB. Если product requirement — preventive bound peak export allocation, текущего returned-size check недостаточно: нужен preflight per-field/per-row size accounting либо bounded streaming contract. **NOT ASSESSED для peak-memory guarantee**; текущему API не приписывается отсутствующее обещание полного RSS.

CSV control of empty samples/schema completeness и semantic interpretation arbitrary unit strings не сертифицированы. RunMetadata и parameters не заменяют утверждённый reproducibility contract. Generic CSV spreadsheet-formula behavior не проверялся: результат здесь оценён как data interchange, escaping сохраняет данные без преобразования их смысла.

## Воспроизводимая независимая арифметика и CSV parser

Скрипт только считает и печатает; не запускает Rust и не пишет файлов. `ols_reduction` — arithmetic reduction source operations, `Fraction` — независимое exact reference вычисление.

```sh
python3 - <<'PY'
import math, csv, io, json, cmath
from fractions import Fraction as F

def csum(values):
    total = correction = 0.
    for value in values:
        nxt = total + value
        correction += ((total-nxt)+value if abs(total) >= abs(value)
                       else (value-nxt)+total)
        total = nxt
    return total + correction

def ols_reduction(x, y):
    xs, ys = max(map(abs, x)), max(map(abs, y))
    def origin(values, scale):
        return values[0] if all(
            math.copysign(1., v) == math.copysign(1., values[0])
            and abs(v) >= scale*.5 for v in values) else 0.
    xo, yo = origin(x, xs), origin(y, ys)
    def offset(v, o, s):
        d = v-o
        return d/s if math.isfinite(d) else v/s-o/s
    mx = csum(offset(v, xo, xs) for v in x)/len(x)
    my = csum(offset(v, yo, ys) for v in y)/len(y)
    cx = [offset(v, xo, xs)-mx for v in x]
    cy = [offset(v, yo, ys)-my for v in y]
    sxx = csum(v*v for v in cx)
    syy = csum(v*v for v in cy)
    sxy = csum(a*b for a, b in zip(cx, cy))
    norm = sxy/sxx
    # For these cases exponent recombination matches source and remains finite.
    if norm == 0.:
        slope = norm
    else:
        sm, se = math.frexp(norm)
        ym, ye = math.frexp(ys)
        xm, xe = math.frexp(xs)
        slope = math.ldexp(sm*ym/xm, se+ye-xe)
    intercept = (math.fma(-norm, xo/xs, yo/ys)
                 + math.fma(-norm, mx, my))*ys
    r2 = 1-csum(math.fma(-norm, a, b)**2 for a, b in zip(cx, cy))/syy
    return slope, intercept, r2

def exact_fit(x, y):
    x, y = list(map(F, x)), list(map(F, y))
    mx, my = sum(x)/len(x), sum(y)/len(y)
    slope = sum((a-mx)*(b-my) for a, b in zip(x, y))/sum((a-mx)**2 for a in x)
    return float(slope), float(my-slope*mx)

X, d, Y, e = 2.**-600, 2.**-1000, 2.**600, 2.**-200
cases = [([0.,1.,2.,3.], [1.,4.,3.,4.]),
         ([-1e308,1e308], [-1e308,1e308]),
         ([-X,X,0.,0.,-d,d], [0.,0.,-Y,Y,-e,e])]
for x, y in cases:
    print('OLS reduction', ols_reduction(x,y), 'exact slope/intercept', exact_fit(x,y))

for mass, angle, omega in [(1e200,1e-200,1e-200), (1.,1e-8,0.),
                            (1.,1e-200,0.), (1.,0.,0.)]:
    ka = math.sqrt(.5)*math.sqrt(mass)*omega
    pa = math.sqrt(2)*math.sqrt(mass)*math.sin(angle/2)*math.sqrt(9.80665)
    K, U = ka*ka, pa*pa
    error = (K == 0 and omega != 0) or (U == 0 and math.sin(angle/2) != 0)
    print('energy', mass, angle, K, U, 'underflow error', error)

fields = ['0','angle,"θ"\r\nnext','0.5','r,ad\n"quoted"',
          '[0,0,0,0,0,0,0]','simulated','model,"x"\nline','1',
          'rk4-fixed','1','0.01','b\r\n"x"',
          json.dumps({'length': {'value_si': 1., 'unit': 'm,"\r\n',
                                'dimension': [1,0,0,0,0,0,0]}}, ensure_ascii=False)]
encoded = ','.join('"'+s.replace('"','""')+'"' for s in fields)+'\r\n'
rows = list(csv.reader(io.StringIO(encoded,newline=''),strict=True))
print('CSV roundtrip', len(rows), len(rows[0]), rows[0] == fields)
print('embedded JSON roundtrip', json.loads(rows[0][-1])['length']['unit'] == 'm,"\r\n')

for values in [[1.,-2.,3.,-4.], [2.,-1.,4.,.5,-3.]]:
    n = len(values)
    bins = [abs(sum(v*cmath.exp(-2j*math.pi*j*k/n)
                    for j,v in enumerate(values))/n) for k in range(n//2+1)]
    ms = sum(v*v for v in values)/n
    spectral = sum(v*v*(1 if k == 0 or n%2 == 0 and k == n//2 else 2)
                   for k,v in enumerate(bins))
    print('direct DFT', bins, 'Parseval residual', spectral-ms)
PY
```

Скрипт извлечён из этого report и выполнен reviewer; все шесть source hashes повторно совпали 06:02:45 UTC. Результаты: ordinary/noisy OLS близок к rational reference; прежний ±1e308 identity — `(1,0,1)`; REC-05 reduction slope=0 против exact rounded slope=1; REC-03 большой-mass/tiny-angle case ненулевой, unrepresentable ordinary-mass case выдаёт underflow guard; CSV parser возвращает одну row/13 fields с точным round-trip. Python результаты не выдаются за Rust tests.
