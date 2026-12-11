# PEND-COMP-01 / SLICE-04 — независимый review comparison и selectors

**Итог: scoped PASS для научной comparison и UI source boundary Wave 2.** Формула, начальные условия, dimensions, phase guards, oracle cases и заявленные finite-horizon budgets подтверждены независимо. Интегрированные selectors/overlay читают observations, сохраняют отдельные bounded histories и корректно обрабатывают проверенные malformed/reset cases. Конкретных новых blocker findings не обнаружено; severity/reproduction для нового blocker отсутствуют. Итоговый integration acceptance остаётся у lead, который выполняет сериализованные Rust checks и actual GUI execution.

## Роль, scope и проверенная версия

- Независимый Agent 12/14, не автор model/plot реализации. Единственный authored path — этот новый report. Предыдущий `.planning/reports/recovery-final-review.md` оставлен неизменным: SHA-256 `22d35a81c8aefb9737f3084f0e7b5cf9420ead31a4cad180a40b8dc1863e1788` совпадает с blob reviewer HEAD `932bb03ef0a34c73fbd3ab1164146c3ff9e39aaf`.
- Reviewer worktree `/tmp/opencode/physica-recovery-final-review`, branch `task/recovery-final-review`, восстановлен из сохранившейся ветки после обнаружения отсутствовавшей директории. Product/state/tasks/test files не изменялись. Subagents не запускались.
- Читался **актуальный main** `/home/convulsive/Documents/Default Project`, сначала `e44d56aa82a08176ca5ba986652fc14cd72bbace`, после добавления plot scope — `0ddfae01a7b5bb53cec72c7ccecffac1bc8fa7f4`. Model интегрирован e44d56a; plot интегрирован 0ddfae0 и byte-for-byte совпал с `a24bdd1:crates/physica-ui/src/plot_panel.rs`.
- Полностью прочитаны утверждённый contract, pendulum.rs, experiment docs, education_panel.rs, plot_panel.rs и implementation reports. Дополнительно проверены core units/finite validators, RK4, runtime observation storage/snapshot contracts, generic CSV row loop, integration fixture и app snapshot/export call sites. Проверка не повторяет весь прежний file-workflow review.
- Cargo, compilation, Rust tests, formatter/clippy, installs и GUI **не запускались**. Main Cargo checks на момент handoff выполнялись lead; их результат здесь не предугадывается. Implementation-authored tests прочитаны как source coverage, не выданы за независимое execution evidence. Python stdlib checks действительно выполнены reviewer: Python 3.14.10, binary64/53-bit mantissa и Decimal 60/80 digits; сторонние numerical packages не устанавливались. Все вычисленные trajectories — **simulated**.

Контрольные SHA-256 повторно сняты **2026-12-11 08:28:28 UTC**; main был clean на 0ddfae0. Номера строк ниже относятся к этим bytes.

| Source относительно main | SHA-256 |
| --- | --- |
| `.planning/contracts/pendulum-comparison.md` | `c6af12fb7e839e796cf8cd00124475f77d9eb8169d2b2b72896c3e46bfdca0cf` |
| `crates/physica-classical/src/pendulum.rs` | `481d025a2967a96f3ab749662a6d594cd4df9567706b8e592765fcc3a958a416` |
| `docs/experiments/pendulum.md` | `5acb552d81e47510ddbf335aab79d91abe521d9e1f535a0359fc91e0a27a4283` |
| `crates/physica-ui/src/education_panel.rs` | `39f38563e99264837adcc490532cff875c6bd2c2299f4d16625084eeca3de08f` |
| `crates/physica-ui/src/plot_panel.rs` | `c4dc747979b9ff3b9f8cd8ea824e2dc4cc6fd6024127b017e3d6d9580aae0e6f` |
| `crates/physica-integrators/src/lib.rs` | `f89ccc8890c981d506dac511b0927dcd1c2f32830ca5e3e104cfb47af2aa38ca` |
| `crates/physica-core/src/model.rs` | `b19332ea506a22d9f9fea74307ded37beb9b01e3d9acf8a7a775dbbfd7961aff` |
| `crates/physica-core/src/units.rs` | `440afea34afa4c6194362a9e4a59df464c11902ecba1a97eeb0a45e609e7f6d4` |
| `crates/physica-runtime/src/session.rs` | `037a97046cef16d51c928339dd76529ad77302aca41902174e3f39d5908366ec` |
| `crates/physica-project/src/export.rs` | `46f46c2ac86f8738503016d6dffac229dcc2cc79d633ce4f1638a47e4e094ea0` |
| `crates/physica-ui/tests/scientific_workflow.rs` | `ca3ebdc406b7d9208d7f8b02d60dce0a8be27ef075ff37a35e3dbce0fb9268be` |
| `crates/physica-ui/src/app.rs` | `1854db966ff1f79fbb636e1e08574d4d63428a1b1d74e93d0a13f4ca59e433a4` |
| `.planning/reports/pendulum-comparison.md` | `105926deb315f8f0fa476b53b90aabfd2fdda992c4b3c6b44cafc771179ba011` |
| `.planning/reports/plot-selection.md` | `11a7fa02325d068f92ce172ea9a9d549fb0866b40c0b80b42ef388117a9b0675` |
| `AGENTS.md` | `c8fdfe11b7a122a528f822998a484c8377a40a0e8d1ad6b1bcff70c23e2e08cb` |

## Независимый вывод и условия применимости — PASS

Для point mass на massless inextensible rod, с углом CCW от нижней вертикали, `r=(L sinθ,-L cosθ)` и `F=(0,-mg)`. Отсюда `τ_z=-mgL sinθ`, `I=mL²`, `θ''=-(g/L)sinθ`. Linearization около θ=0 даёт `θ''+Ω²θ=0`, где `Ω=√(g/L)>0`. Общий ответ — `A cos(Ωt)+B sin(Ωt)`. Для **исходного release при t=0**, `θ(0)=θ₀`, `θ'(0)=0` получаем `A=θ₀`, `B=0`, поэтому:

```text
θlin(t) = θ₀ cos(Ωt)
θlin'(t) = -θ₀ Ω sin(Ωt)
θlin''(t) = -Ω² θlin(t)
Ω = √(g/L),  T₀ = 2π/Ω
```

В t=0 reference равен signed θ₀ и имеет нулевую derivative. При θ₀>0 начальная acceleration отрицательна; при θ₀<0 знак меняется. Cosine даёт чётное продолжение по отрицательному времени, согласованное с release from rest. Это reference исходной initial-value problem, а не решение заново с instantaneous `[θ,ω]`; ненулевой supplied ω не должен переопределять amplitude/phase reference.

`[g/L]=s^-2`, `[Ω]=s^-1`, `[Ωt]=1`; angle в SI dimensionless с сохранённой unit `rad`, derivative — `rad/s`. Mass сокращается. `pendulum.rs:171,208-214,299-322` использует именно configured initial_angle/time, публикует ID `small_angle_reference`, label `Small-angle approximation`, `DIMENSIONLESS` и `rad`. Original state order/equation/parameters и model version=1 сохранены. Byte-comparison с e44d56a^ подтвердил неизменность десяти прежних definitions/methods, energy arithmetic и первых пяти observable blocks.

При `sinθ=θ-θ³/6+…` leading force discrepancy кубическая по angle; из этого не следует универсальная trajectory tolerance. Для libration `0<|θ₀|<π`, `T/T₀=1+θ₀²/16+O(θ₀⁴)>1`, поэтому фазовое расхождение накапливается с horizon. Для больших углов overlay иллюстрирует предел linearization. Experiment docs (`:45-61,93-100`), education panel (`:12-16,23-30`) и plot tooltip (`plot_panel.rs:213-218`) корректно отделяют model approximation/phase drift от solver error. Универсальный amplitude cutoff или exact RK4 energy conservation не заявлены.

Независимые источники повторно открыты reviewer 2026-12-11: [OpenStax 15.4](https://openstax.org/books/university-physics-volume-1/pages/15-4-pendulums), [MIT pendulum](https://underactuated.mit.edu/pend.html), [DLMF 22.2](https://dlmf.nist.gov/22.2), [DLMF 22.11.4](https://dlmf.nist.gov/22.11#E4). Упоминаемый OpenStax учебный угол не принимается за общий numerical error budget.

## Phase/finite boundary и compatibility — scoped PASS

`observe:142-170` сначала валидирует finite time и ровно два finite state components, затем прежнюю energy boundary. Parameter constructors/with_parameters вызывают schema validator; L,g,m имеют minimum MIN_POSITIVE и finite values. Поэтому helper не получает NaN/negative/zero L/g из разрешённого model construction path.

`small_angle_reference:300-322` сначала обрабатывает `θ₀==0`, включая -0, возвращая 0 без frequency/phase/trig. Это не обходит внешние time/state/energy checks. Для ненулевого amplitude он считает `sqrt(g)/sqrt(L)`, потом phase, проверяет nonfinite либо zero phase при nonzero time **до** cosine и проверяет finite output. При допустимых positive-normal L/g square-root ratio лежит примерно от `1.1125369292536007e-308` до `8.988465674311579e307`, поэтому он сам остаётся положительным finite; в частности t=0 не превращается в `∞*0`.

| Независимая arithmetic/source проверка | Результат |
| --- | --- |
| L=2, g=8, θ₀=±.2; 12 signed quarter/half/full-period oracle times на amplitude | 24 binary64 controls PASS; maximum absolute deviation от exact quadrant factors `8.572527594031473e-17 rad`, ниже source budget `2e-15 rad`. Oracle не использует period APIs или nonlinear integration. |
| L=1e200,g=1e-200,t=±1e200 и обратные scales/t | Phase=±1, θlin для θ₀=.25 равен `0.13507557646703494 rad`; t=0 даёт .25. |
| L=MIN_POSITIVE,g=MAX,θ₀=.25,t=±MAX | Phase overflows, source возвращает InvalidTime до cosine. При t=0 возвращает .25. |
| L=MAX,g=MIN_POSITIVE,θ₀=.25,t=±MIN_SUBNORMAL | Nonzero phase rounds to zero, source явно возвращает InvalidTime до cosine. |
| θ₀=±0 при extreme L/g и finite ±MAX times | Reference=0 без формирования phase; bad time/state всё равно rejected до helper. |
| REC-03 named case m=1e200,L=1,g=9.80665,θ₀=θ=ω=1e-200,t=0 | Прежняя finite energy `5.403325000000001e-200 J` сохраняется; appended reference `1e-200 rad`, rejection не добавлен. |
| Ordinary tiny-angle case θ=1e-8,t=0; zero equilibrium | Finite observation остаётся допустимой, reference соответствует configured release; equilibrium reference=0. |
| Named representable period scales L/g=1e±400 при finite matching time scale | Прежние period methods byte-identical; новые reference outputs finite. |

Authored source tests отдельно проверяют signs/schema/t0, quadrant oracles, cos(1), guards, нулевую амплитуду и nonfinite/shape failures (`pendulum.rs:341-506`). Это meaningful oracle coverage; reviewer не утверждает execution этих Rust tests. Reject ненулевого underflow phase прямо предусмотрен утверждённым contract. Finite output при огромной phase не доказывает точность phase, что docs явно ограничивают. Конкретного нарушения **названных прежних valid cases** новой boundary не найдено; all-f64 perfection не требуется и не утверждается.

## Finite-horizon budgets против независимого nonlinear reference — PASS

Source test (`pendulum.rs:509-555`) имеет θ₀=.01 rad, L=1 m, g=9.80665 m/s², m=1 kg; horizon `2T₀`, 512 coarse / 1024 fine RK4 steps и 513 общих sample times, включая endpoints. Условия `[1e-7,1e-6) rad` для max model discrepancy и `<1e-9 rad` для grid difference не распространяются на другие amplitudes/horizons. Fine и coarse реально вычислены на разных grids; matching times заданы integer indices, nonlinear equation autonomous.

Reviewer выполнил отдельный exact-trajectory reference, который **не является вторым RK4**. Из energy integral при `k=sin(θ₀/2)`, `u=√(g/L)t`, `s=sin(θ/2)/k` следует `(ds/du)²=(1-s²)(1-k²s²)`, `s(0)=1`, `s'(0)=0`. Отсюда release solution `θ(t)=2 asin(k cd(u,k))`. Для вычисления использован Fourier ряд DLMF 22.11.4:

```text
k cd(u,k) = (2π/K) Σ[n>=0] (-1)^n q^(n+1/2)
                         cos((2n+1)πu/(2K)) / (1-q^(2n+1))
q = exp(-πK'/K), K = π/(2 AGM(1,√(1-k²))), K' = π/(2 AGM(1,k)).
```

Decimal calculation использовал exact binary64 inputs через Decimal.from_float, π из Machin formula `16 atan(1/5)-4 atan(1/239)`, Taylor sin/cos/asin с остановкой по precision и 18 Fourier terms. Здесь q≈`1.5625065104549835e-6`; conservative omitted-tail bound для θ после 18 terms `<3.1e-107 rad`, существенно ниже decimal rounding. Повторение при 60/80 digits согласовало θ на sampled times до `1.56e-60 rad`; initial-condition residual при 80 digits `4e-81 rad`. Это контроль конкретного reference computation, не interval-arithmetic certification.

| Вычисленная величина на 513 declared times | Reviewer result |
| --- | ---: |
| Binary64 horizon, h coarse | `4.012818585178081 s`, `0.00783753629917594 s` |
| Exact-reference max nonlinear vs linearized | `6.884423144653478e-7 rad` |
| Max находится на sample index/time | `450`, `3.5268913346291733 s` |
| Python reproduction source-like fine RK4 vs published linearized formula | `6.884631720545202e-7 rad` |
| Python coarse/fine grid difference | `3.135632727861021e-10 rad` |
| Coarse vs independent nonlinear reference | `3.344441184792144e-10 rad` |
| Fine vs independent nonlinear reference | `2.088515756515234e-11 rad` |
| Binary64 published linearized formula vs high-precision linearized reference | `1.142785654506237e-17 rad` |
| Exact nonlinear T, T/T₀ | `2.0064218327189637 s`, `1.0000062500358075` |

Дополнительный независимый perturbation control из `y''+y=a²y³/6+…`, `u=Ωt`, дал `θ=a cosu+a³[u sinu/16+(cosu-cos3u)/192]+O(a⁵)`; его maximum difference с elliptic reference в этом case `3.08424e-11 rad`. Это согласуется с физическим происхождением модельного discrepancy и положительным lower budget. Grid difference примерно в 2195 раз меньше model discrepancy; отдельный exact reference дополнительно подтверждает разрешённость различия. Source правильно называет grid difference diagnostic, не certified solver error bound. Данные Python не выдаются за Rust execution или гарантию другого horizon.

## Plot selectors/overlay — independent source gate PASS

Полный `plot_panel.rs` проверен, включая девять source tests. Production code (`:1-456`) не вызывает model/derivative/stepper, не читает state для physics, не вычисляет cosine/period/energy. Все y values поступают через `preview_value` из `ObservationSample`; x — simulation timestamp sample. Нет подстановки current angle вместо configured reference и нет восстановления пропущенных scientific observations.

| Требование / конкретная атака | Проверенное поведение |
| --- | --- |
| Defaults и axes | Primary=Angle, Energy=Total, overlay=true (`:162-177`). Typed mappings `:63-108` согласуют IDs с rad/dimensionless, rad/s/inverse time и J/energy. Primary и energy рисуются отдельными plot IDs и axes (`:255-274,426-430`). |
| Переключить angle→angular velocity→angle и все energy choices без нового snapshot | Все шесть histories обновляются независимо от selection (`:370-376`); selectors только выбирают соответствующую deque (`:277-292`). UI строит points после controls в том же frame, `.changed()` reset-ит plot bounds. Новые units не смешиваются с прежним buffer. |
| Overlay off/on или переход к angular velocity | Reference points сохраняются в отдельной history. `overlay_points` выдаёт их только для angle && enabled, поэтому rad reference не накладывается на rad/s (`:289-292`). Checkbox default-on, tooltip обозначает limits/model discrepancy. |
| Reference fixture 17.25, -32.5 и shuffled observable order | Lookup по ID, значения копируются дословно; схема не использует индексы model output. Такие deliberately distinct source-test values проверяют transport, не повторяют формулу model. |
| Получены только revisions 0 и 10; повторный paint того же revision | Добавляются только две received latest samples; повторный revision не дублируется (`:335-337`). Scientific output с 11 observations не превращается в 11 invented preview points. |
| Более 2000 received points, включая hidden series | Каждая из шести deque ограничена 2000; перед push oldest удаляется (`:400-405`). Selection сразу использует retained полученные points. Нет общего buffer с меняющейся unit. |
| Reset t=0 пропущен, новый generation имеет большие time/count/revision | Generation reset распознаётся **до** duplicate revision guard; `clear_histories` очищает все visible/hidden histories, last_time и issues (`:309-337`). Старые run points не смешиваются; choices/overlay сохраняются. |
| Fallback revision/count regression, changed parameters/metadata или sample time <=previous | Histories очищаются до нового accepted append (`:318-333,363-378`). Simulation timestamp используется из sample, не wall-clock. |
| Для любого из шести IDs: absent/duplicate/NaN/±Inf/wrong dimension/wrong unit | Проверяется точно один matching ID и finite/typed metadata (`:382-398`); invalid value не попадает в эту deque. Duplicate не выбирает первый/последний произвольно. Остальные valid series продолжают обновляться. |
| Bad hidden series затем выбрана без нового snapshot | SeriesIssue кеширован отдельно; UI показывает её при активном primary/energy/overlay (`:239-243,294-307`). Старые valid points остаются; новое valid observation снимает issue и добавляет point. Repaint same immutable revision не превращает изменённую fixture в новый accepted sample. |
| Sixth reference отсутствует, original five валидны | Original five остаются доступны. Enabled angle overlay получает Missing warning; synthetic reference в UI не генерируется. |
| latest_sample=None, nonfinite sample time или non-simulated sample/run provenance | Явный panel notice, invalid sample не добавляется (`:348-361`). Metadata change может сначала очистить старый run. |
| Provenance/preview labeling | Heading, line legends и notes показывают simulated и bounded/coalesced preview; отдельно сказано, что scientific CSV использует full recording (`:193-197,446`). |

Reviewer независимо выполнил abstract Python reduction six histories и validator branches с input-ledger expected timestamps/values: **42** controls = 6 series × (Missing, Duplicate, NaN, +Inf, -Inf, WrongDimension, WrongUnit), shuffled order, hidden selection и valid recovery; все прошли. Отдельные six-history capacity checks приняли 2007 samples и сохранили ровно inputs indices 7..2006. Generation-before-dedup controls проверили как одинаковый revision новой generation, так и больший. Это не исполнение Rust/egui и не претензия на exhaustive thread/UI schedules. Основное source reasoning не зависит от правильности reduction.

Bad points **пропускаются**; старые valid points сохраняются, Line соединяет имеющиеся preview points. UI заявляет coalesced preview, который может пропускать samples, и показывает current validation issue. Непрерывность scientific recording, наличие каждого промежуточного sample или interpolated accuracy этим renderer не обещаются. Дублирование unrelated unsupported ID не загрязняет selected typed histories; generic runtime/CSV имеют собственную validation boundary. Это соответствует scoped selected-series contract.

## Retained scientific output и предел итогового gate

Static integration trace: model append шестого output → runtime validated ObservationSample → every accepted sample в observations → RecordedRun (`session.rs:144-150`) → CSV `for value in sample.values` (`export.rs:56-122`). App передаёт run.samples и не экспортирует plot histories (`app.rs:598-609`). Поэтому шестой reference попадает в full scientific export независимо от overlay toggle/selected primary, coalesced previews и 2000-point eviction. Integration fixture (`scientific_workflow.rs:37-75`) проверяет 101 retained samples без consumption snapshots, шесть variables/sample и reference row при t=.5. Это source coverage, не independently executed Rust integration test.

**Scientific/model comparison и plot source boundary gate PASS** для проверенной версии и указанных cases. Новый физический observable допускается как linearized reference с documented limitations; selectors/overlay сохраняют units, provenance и source ownership. Все claims об accuracy ограничены объявленным amplitude/horizon/grid. Actual rendered layout, клики/keyboard/plot interaction в native GUI, platform execution, Cargo/typecheck/test outcomes, peak RSS и все f64 scales reviewer не проверял. Lead выполняет необходимые Rust checks и live GUI acceptance перед закрытием Wave 2/SLICE-04; этот report не подменяет их результат и не открывает новых product tasks из гипотетических architecture concerns.
