# Архитектура CADCraftGOST

## Действующее основание

Исходная архитектура CADCraft описана в [docs/architecture.md](docs/architecture.md). `geom` → `doc/color` → `fonts/render/constraints` → `io` → `engine` → `ui-egui/mcp` → приложения. Документ — copy-on-write `Drawing`; команды JSON и интерактивные машины используют один `Session`. Отмена сохраняет состояние документа, а не выполняет обратную геометрию.

## Текущее разделение модулей

| Компонент | Расположение | Назначение |
|---|---|---|
| Engine Extension API | `crates/engine/src/extensions.rs` | Неизменяемые дескрипторы, команды/меню через существующий `CommandSpec`, события, точные пары COPY, подготовка clipboard |
| Оформление ГОСТ | `extensions/gost.rs`, `extensions/gost/*.rs` | Профиль ЕСКД, книга листов, рамки, инженерные знаки и технические требования |
| Версионируемые нормы | `data/gost/*`, `extensions/gost/standards*`, `crates/engine/build.rs` | Каталог источников и typed policy; проверка выбранных редакций при сборке, нормативная идентичность документа |
| Геометрический нормоконтроль | `extensions/norms.rs` | Отдельный read-only анализ пересечений/интервалов с ограниченными бюджетами; нормативная политика вызывается из профиля |
| Спецификации | `extensions/specification.rs` | Состав, редактируемые таблицы, пагинация и ассоциативные позиции |
| Drawing Extension | `extensions/drawing.rs`, `crates/geom/src/drafting3d.rs` | Сохранённые многогранные виды/сечения и привязки размеров; пока не B-Rep |
| Общие метаданные | `extensions/data.rs` | Ограниченные версионированные записи DXF xdata `CADCRAFTGOST` |
| UI Extension API | `crates/ui-egui/src/extensions.rs`, `extensions/gost/*` | Команда → имя диалога → render function; только вызовы без параметров открывают окно |
| CLI/MCP | `apps/cadcraft-cli`, `crates/mcp` | Тот же реестр engine, без отдельного языка команд |
| Изолированный B-Rep worker | `tools/solidcraft-bridge` | Публичные STEP/IGES, `.sc`, точный HLR и ограниченный display mesh SolidCraft/SolidCore |
| Host transport и native curves | `crates/io/src/model_worker.rs`, `native_models.rs`, `model_projection.rs`, `model_preview.rs` | Ограниченный child-process JSON-RPC, fingerprint источника, четыре кэшированные модели; без зависимости engine от SolidCraft |
| Связанные модели | `extensions/models.rs`, `engine/model_io.rs`, `doc/model_{projection,preview}.rs` | JSON-команды, NOD XRECORD, frozen native curves и подготовленные транзакции без I/O на UI completion |
| Менеджер и 3D-просмотр | `ui-egui/extensions/models*` | Фоновые UI-задания с UID/revision guards; временная Drawing, существующие Frame/renderer и отдельный GPU layer |
| Шрифт | `assets/fonts/opengost`, `crates/fonts` | Офлайн OpenGost Type B, OFL-1.1, разрешённое исключение форка |

Это compile-time Extension API, не динамический Plugin ABI. Порядок регистрации: оформление → спецификации → связи видов. `DocumentChange` заимствует `before: Arc<Drawing>`, UID исходного документа и ID команды. Callbacks выполняются внутри существующего guard/Undo команды; ошибка откатывает всю транзакцию. COPY передаёт точные пары старых/новых handles, собираемые только для объектов с обслуживаемыми связями. Нативные команды не ищут ГОСТ-генераторы и не знают их имён: подготовленное имя листа передаётся через `CommandContext`.

### Изоляция продуктовых значений по умолчанию

`Session::empty`, `Session::new` и `Session::new_drawing(metric)` сохраняют нативные контракты CADCraft. `Session::new_document(Drawing)` принимает подготовленный документ с чистой базой Undo/сохранения. Продуктовые хосты выбирают `engine::extensions::session()` (Start) или `new_session()` (CLI/MCP). `NEW` использует зарегистрированный `DrawingPreset`; явные дюймовые документы и открытые файлы не преобразуются.

Feature `gost` включена по умолчанию и явно передаётся через engine, ui-egui, mcp и три приложения. `cargo build -p cadcraft --no-default-features` и аналогичная CLI/web-сборка исключают ГОСТ-команды, бизнес-модули, callbacks и диалоги, сохраняя нативное черчение и opaque XDATA. Функциональные DXF/Undo-сценарии и проверка трёх хостов входят в `cargo xtask extensions`, также добавленный в общий CI. Восемь gate прошли; настоящие GUI с расширениями и без них проверены на Linux. Результаты: `tests/benchmarks/modular-extensions-20261119.json`.

### Desktop-хранилище

Workspace, логи, support, autosave и eframe `app.ron` выбираются одним `Env::config_dir`. Сам `NativeOptions::persistence_path = None` означает глобальный store eframe, а не отключение: поэтому host всегда задаёт явный файл. Пустой `CADCRAFT_CONFIG_DIR` использует приватный временный store с RAII-удалением; постоянные пользовательские каталоги не читаются и не изменяются. Пользовательский `SAVEFILEPATH`, сохранённый внутри выбранного профиля, остаётся явной настройкой владельца.

### Нормативная идентичность

Профиль `rf-2026-v1` и каталог — внешние JSON-данные исходного дерева. Build script
проверяет их схему, комплектность, применимость редакций в РФ на дату снимка,
отсутствие преждевременного выбора будущих редакций и соответствие потребляемых
правил выбранным редакциям. Он генерирует typed constructor и исходную запись
профиля для infallible фабрики документа; неверные bundled данные не допускаются
к сборке. При отключённой feature `gost` генерация не выполняется.

Документ хранит только версионируемый выбор и алфавит в NOD XRECORD
`CADCRAFT_GOST_PROFILE`. Неизвестные записи расширений сохраняются через
`Drawing::foreign`; префикс `CADCRAFT` не означает, что reader уже моделирует запись.
Ранее открытые документы без записи остаются `legacy-unversioned`. Выбор профиля
не преобразует единицы или геометрию, а неизвестная версия возвращает ошибку.
Политика оформления, полнота нормативного охвата и официальный контроль документа —
разные свойства; каталог источников не является сертификатом.

Размеры листов таблиц 1–2 ГОСТ 2.301-68 компилируются тем же build script из
`gost-2-301.basic-sizes` и `gost-2-301.additional-sizes` каталога в статический
`gost_formats.rs`. В runtime нет второй таблицы размеров или JSON-разбора
для проверки формата. `gost::formats` обслуживает создание, смену формата,
распознавание и проверку рамок книги. `gost.sheet.formats` отдаёт этот же каталог
тонкому UI; два диалога разделяют один immutable cache, ошибка загрузки явная.

Числовые отклонения и угловые/предельные размеры форматирует общий native
render, не ГОСТ-обёртка. `DimStyle.suppress_zero_tolerances` хранится отдельно
от DIMTZIN и сохраняется в CADCRAFT XDATA записи DIMSTYLE; новый ГОСТ-профиль
включает её, native default оставляет выключенной.
`GdtTol.projected` принадлежит отдельному отсеку допуска и компонуется общим
`compose_frame`. ГОСТ-обёртка применяет его к первому значению; она не подменяет
теоретически точные размеры длины/положения ошибочной строкой высоты.

В ручной спецификации количество сохраняется JSON-числом либо «Техн.»;
engine разрешает дробь/единицы только для материалов. Размеры граф и
разбиение страниц остаются в engine, UI не вычисляет и не округляет
количества. Для бумажной таблицы единицы выводятся в примечании.

`gost/profile_lines.rs` проверяет свойства кривых в конкретных вхождениях
блоков, без разворачивания/копирования геометрии. Контекст наследования
заимствует имена слоёв и типов линий из Drawing. Обход ограничен общим
бюджетом посещений и глубиной; внешняя вставка служит целью навигации.
Проверка профиля не подменяет plot-style/viewport/clipping render pipeline.

Основная надпись хранит явный код формы `1`/`2`/`2a` в метаданных листа.
Для старых записей без кода он восстанавливается из описания нативного блока;
независимая форма 2 не включается в автоматическую графическую книгу.
Спецификации и независимые текстовые листы используют одну геометрию формы 2.

`gost/profile_text.rs` измеряет номинальную бумажную высоту обычного текста:
для вложенного affine преобразования — перпендикулярное расстояние до
базовой линии, без shaping и копирования геометрии. Модельный текст и
специальные аннотации не получают выдуманную бумажную высоту; неподдержанные
контексты и бюджеты отражаются в неполноте отчёта.

`gost/materials.rs` хранит пользовательский каталог в документе и делегирует
применение обозначения книге листов; свойства не участвуют в расчёте массы.
`gost/fasteners.rs` строит парные 2D-изображения по явным размерам, сохраняя
параметры в метаданных INSERT. Каталог нормативных типоразмеров не подразумевается.
`gost/treatment.rs` хранит явный текст и смещение наконечника локальной
выноски. Engine владеет native геометрией и copy-on-write при правке общей
вставки; UI только вводит параметры. Зоны обработки, определяющие размеры
и проверка инженерных свойств остаются ручными.


### Граница с upstream

Нативные команды сохраняют владение проверками параметров, транзакцией и Undo. Точки подключения ограничены реестром команд, post-command событием, точными парами COPY, подготовкой clipboard и двумя overrides (`layout.new`, `centermark`); бизнес-реализации и окна находятся в `extensions/*`, без обратных re-export. Feature-off CI проверяет сохранность нативного поведения и неизвестных данных DXF. Настройка бренда/пакетов отделена от этих инженерных модулей.

Проверка upstream строит только временный кандидат (`scripts/check-upstream.sh`), никогда не продвигает ветки автоматически. Процедура review, стабильные локальные ревизии и недеструктивный откат описаны в `docs/releasing.md`.

## Целевая ответственность

- SolidCraft/SolidCore: параметрическое моделирование, B-Rep, STEP/IGES, детали и сборки.
- Drawing Extension: получение точных проекций, разрезов, геометрических ссылок и измерений; отображение редактируемыми сущностями CADCraft.
- GOST Extension: нормативные профили, оформление, аннотации, требования, спецификации и нормоконтроль.
- CADCraft: 2D-документ, существующий рендерер, обмен, команды, транзакции и пользовательский интерфейс.

Нативный B-Rep-путь — отдельный Rust-worker без переноса GUI. Протокол
`cadcraft-model-worker/1` использует `craft-jsonrpc`, сохраняет рациональные коники,
явные поля качества, нормализованные единицы и fingerprint источника. `.sc`
разбирается публичными `solidcraft-doc`/`solidcraft-format`: исходный Document,
миграции, Model evaluation и world placement, без доверия preview/cache.
Материалы и обозначения передаются только при наличии сохранённых значений.

Host `model_worker::Client` ограничивает кадры/ожидание, отличает remote error от
поломанного transport и завершает собственный процесс. `model_projection::decode`
проверяет весь результат до создания native geometry; conic становится rational
quadratic SPLINE, cubic/Bezier — clamped SPLINE, круг/дуга/отрезок остаются native.
Сохраняются source indices, интервал, направление дуги, качество и видимость;
тесселяция или подмена неопределённых линий точными не выполняется.

Native HATCH хранит взаимоисключающие polyline/bulge vertices либо directed
line/arc/ellipse/rational-SPLINE edges. DXF codec сохраняет точные границы;
clockwise complementary angles и geometric ellipse angles преобразуются явно.
Rendering имеет общий point budget и не меняет хранимую геометрию. AREA сохраняет
аналитические line/arc/ellipse terms, SPLINE использует существующую numerical
span policy. Старый polyline refill не подменяет curved paths: source edit явно
снимает неподдерживаемую ассоциативность с сообщением. REGION остаётся
polyline/bulge-only и отвергает curve-path payload при десериализации.

Host подключён к desktop и CLI через семь `ModelHooks`: загрузка, точный вид,
точный разрез, preview, проверка fingerprint, discovery references и resolve point.
Saved records хранят полный provenance, ревизии и замороженные редактируемые
native curves; preview никогда не попадает в документ,
размеры или измерения. Refresh меняет ревизию источника, но не подменяет старые виды:
они явно становятся stale. Проверка SHA до/после точного вида запрещает новую
геометрию из изменённого файла даже при наличии старой модели в кэше.

Raw quality и covered/uncertain provenance не переписываются. Обычный вид может
исключить uncertain piece только при подтверждённом upstream coverage contract,
когда тот уже покрыт видимой геометрией; uncovered uncertainty требует явного
разрешения неполной геометрии. Это не формальное доказательство точности HLR.

Настоящие native/STEP/IGES CLI → Drawing → DXF сценарии, native GUI import,
orbit и Front view, Undo/Redo и изменение источника проверены на Linux.
Полная ассоциативная перестройка, межревизионная топология и ресурсная изоляция
требуют отдельной приёмки; payload-local indices не являются постоянными именами.
Reference RPC использует реальные upstream NameCells и явные статусы
потери/неоднозначности. Host валидирует bounded discovery/point audit и SHA до/после
вычислений; engine не читает файлы. `models::dimensions` создаёт native DIMENSION
по двум точным world anchors. Document event перепроецирует только кэшированные
точки при изменении размещения вида, не вызывает worker. Связь и audit сохраняются
в XDATA; stale/missing/nested view видимо помечает размер `?`. COPY/clipboard
переносит пару «вид + размер» через настоящую карту handles, без nearest matching.
GUI discovery/resolve выполняются в фоне, completion проверяет UID/revision/space
и ревизию linked source перед guarded transaction. Полная автоматическая
межревизионная перестройка видов и размеров этим не подменяется.

`model_section::Section` отделяет исходные body placements от result-local
топологии boolean. IO переиспользует exact projection converter, проверяет
плоскость/basis, compact mapping, topology bounds, provenance и directed cap loops;
входные кривые не аппроксимируются. Worker вычитает исходные outward coplanar
области из merged cut faces перед выдачей крышек.
Multi-span planar splines преобразуются через public checked `NurbsCurve::pieces`:
homogeneous knot insertion, polynomial spans до degree 9 и positive-weight
rational quadratic spans с projective endpoint-weight normalization.
Выборки, polygonization, распознавания эллипса и fitting нет. Это сохраняет
native planar-read tolerance contract, не вводит symbolic/global-error certificate.
Более высокие rational degrees без поддерживаемого Seg2-представления отклоняются;
число controls/spans ограничено до decomposition, каждая выдача входит в общий cap budget.
`models::sections` добавляет HATCH overlay в общий installer, сохраняет audit
в SavedView.provenance.section и явно возвращает empty/no_intersection без мутации.
3 мм бумажного шага хранятся как model-space pattern delta с reciprocal INSERT
scale. Малый отдельный style marker переживает clipboard-remapping; document event
отклоняет нарушающие стиль generic/nested transforms без чтения большого Store.
Source-anchor validation отвергает удалённые/исключённые тела и точки вне kept side.
GUI section completion использует тот же UID/revision/space/source guard, что и вид.
Presentation `cutaway` сохраняет прежний вид за плоскостью; `detached`/`imposed`
устанавливают только native cap outlines и HATCH с основным/тонким контуром.
Общий installer всё равно проверяет полный projection payload и сохраняет raw
quality/provenance, даже если retained-body curves не рисуются. Структурная
валидация и отказ на uncertainty не обходятся переключением presentation.
Cross-section dimensions дополнительно ограничены рассечённым body и плоскостью.
Два новых представления не вводят иной worker protocol и не подменяют отсутствующее
автоматическое оформление/перестроение; требования ручной проверки сохраняются.
Полные круговые outer cap boundaries получают центровые оси автоматически.
Тот же bounded native-stroke builder используется `gost.center`, без промежуточной
геометрии для подсчёта числа элементов. Круговые центры группируются по точным
координатам с канонизацией ±0; геометрическая подгонка не выполняется.
Штрихи и промежутки распределяются симметрично с полным штрихом на пересечении
и обоих концах. Автоматический выход 3–4,5 мм обеспечивает допустимый рисунок
около порога 12 мм; явно заданный несовместимый выход отклоняется атомарно.
Standalone axes сохраняют `extension_auto` и пересчитывают его после изменения
радиуса; cap axes остаются frozen в управляемом блоке вида.

`gost::standards::next_letter` вычисляет свободное обозначение по native TEXT/MTEXT
модели, всех layouts и block definitions, включая неиспользуемые. Один битовый
набор обслуживает весь неиндексированный алфавит без heap allocations на подпись;
`BTreeMap<u32,u32>` выделяет узел только для встреченного цифрового индекса.
Лимиты — 100000 сущностей и 8 МиБ исходного текста, отказ без fallback «А».
Сканирование запускается только при создании, не из `Interactive::prompt`.
Общий MTEXT decoder сохраняет отображаемый текст нижних индексов без
ложного `/`; общий caption builder сохраняет обычный TEXT для букв и native MTEXT
для цифровых индексов. Static annotations и legacy polyhedral view используют
один builder, а редактор принимает вычисленное обозначение из canonical response.
Счётчика/нового XRECORD для букв нет; Undo и DXF не требуют синхронизации кэша.
Это ещё не система связанных обозначений и не перенумерация при смене порядка.
Legacy polyhedral caption вычисляет печатное отношение из `View.scale`
(model mm / paper mm) при штатном `prepared`, включая перестроение источника.
Отношение всегда явно, в том числе 1:1; зависимости от title-block SCALE
или отдельного обновления при смене реквизитов нет. Decimal point заменяется
на запятую в той же строке, без второго выделения памяти. Геометрия вида,
размерные измерения и бумажные высоты этим форматированием не изменяются.
`gost::annotations::CuttingPlane` и `cutting_plane` задают одну проверенную
геометрию разомкнутых штрихов/стрелок с optional lettering; объекты выдаются
через monomorphized callback сразу в документ или существующий буфер.
Временных arrow vectors и промежуточных handle strings нет.
`gost.section label:null` и интерактивный `NoLetters` обходят сканирование
алфавита, вычисление высоты букв и guard неиспользуемого слоя GOST-TEXT.
Назначение — §7.5; геометрическая симметрия и parent-view связь не подразумеваются.

`models::section_notation` хранит source-bound обозначение в
`SavedView.provenance.section.notation` v3 (`kind`, точное `source_marks`). Активен только `source_view`;
`original_source_view` — неизменяемый audit, `missing_source` не перепривязывается.
Source и target — native paper INSERT одной модели/ревизии на одном mm-layout.
Малый handle-free XDATA marker проверяется до декодирования Store и mark payload;
обычные projected curves не требуют JSON allocations ради фильтрации обозначений.
Trace плоскости вычисляется в сохранённом basis исходного вида, размерные
штрихи/стрелки строятся в paper mm общим `CuttingPlane`, затем переводятся в
source-local координаты с учётом base блока. Caption использует общий
`view_caption` и фактический масштаб результата. MOVE не требует перестройки
геометрии обозначений; изменение масштаба/ориентации исходного INSERT запрещено.
Clipboard переносит активную связь только между реально переданными native views,
не snapshot placeholders; source-only копия очищает только скопированные
осиротевшие marks. Frozen geometry и raw HLR quality остаются отдельным контрактом.
`models::section_projection` добавляет optional immutable axis/offset constraint:
along-trace для вынесенных сечений/разрезов, fixed для наложенных. Новые
source-bound запросы включают его по умолчанию; явный `projection_link:false`
сохраняет независимое положение. v1/v2 notation при bounded decode мигрируют в v3:
v1 остаётся independent, v2 сохраняет constraint; оба остаются cutting-plane,
без движения или переклассификации сохранённой геометрии.
`sections::prepare_request` до worker I/O складывает frame вокруг следа секущей
плоскости в source basis; installer совмещает геометрию со следом.
Наложение сохраняет исходную модельную координату вдоль следа и фактический
масштаб источника; центрируется только поперёк следа. Общий bbox источника не
задаёт продольную координату сечения детали переменного профиля.
Канонический `at` возвращается в UI и сохранённые parameters.
Event order: ordinary projection family → section style → section projection
translation → source notation cleanup → exact dimensions. Так MOVE предка
попадает в section source до переноса результата, а общая selection не двигает
результат дважды. В callback меняется только INSERT; 3D rebuild не подразумевается.
Prefilter замечает effective paper-unit изменения marked layouts, в том числе
header fallback; unrelated model units не меняют explicit-mm sheets.

При linked detached/imposed, одинаковом фактическом масштабе и без явной буквы
канонический запрос включает `symmetry_axis` в native cap XY. `cadcraft-section/3`
возвращает обязательные nullable `symmetry` и `axis_span_mm`; анализируется одна
исходная деталь, в том числе несколько областей материала. Четыре поля symmetry
сохраняют контракт существующей notation v3. Продольный размер оси берётся из
native экстремумов, а не из проекции bbox или контрольного многоугольника.
Worker проверяет полное отражение материала и отдельно всей отображаемой
линейной геометрии; объединение заполненных контуров не скрывает внутренние линии.
Соответствие кривых целиком подтверждается native planar Boolean,
границами Bernstein или `Curve::proved_overlap`, без выборочных точек/подгонки.
Неразрешённый native запрос — ошибка, а не догадка `symmetric:false`.
Host проверяет центр и span по общему `Section::conservative_bounds` материала
и дополнительных контуров, без tessellation. Raw HLR quality не меняется.
Подтверждённая симметрия использует общий `gost::axes::AxisPattern`, без стрелок,
букв и caption; наложенный результат не дублирует ось в source block.
Изменение verified target block запрещено до EXPLODE. Source MOVE/Undo и
orphan freeze сохраняют прежние правила; это не B-Rep rebuild (§7.11).

`restore_axial_cavities` выводится из presentation: true для detached/imposed,
false для cutaway. Отказаться от условия §7.9 подменой canonical flag нельзя.
Native untrim восстанавливает только подтверждённые входные петли осевых полостей;
half-space открытого листа даёт полные native-контуры в секущей плоскости.
Исходное тело и материальные cap loops не изменяются. Coplanar source faces
вычитаются native sheet Boolean с проверкой ancestry; новые края без origins
остаются обычными границами материала.
`Section.outlines` хранит native открытые/замкнутые цепочки с source-face provenance,
`SectionCap.outline_omissions` — только диапазоны подавляемых отображаемых рёбер.
HATCH остаётся исходным материалом. Общий doc validator проверяет диапазоны,
ссылки и связность графа cap/outline; независимые части не принимаются за §7.9.
IO проверяет оригинальные face IDs и aggregate counts/controls до wire decode.
HLR получает оставшийся track allowance; фактические pieces/controls проверяются
после native вызова до wire allocation. Сам native HLR выделяет внутренние
piece vectors до возврата: жёсткая граница его внутренних allocations не заявлена.
Для detached/imposed raw retained-body HLR остаётся аудиторскими данными,
но не входит в геометрию чертежа (`retained_projection_drawn:false`).
Host принимает только отдельно проверенные native caps/contours при intact
closed imported source; raw sampled/uncertain/unsupported HLR не объявляется
analytic и не переносится в блок. Обычные виды и cutaway сохраняют строгую
проверку отображаемого HLR. Native ошибки операции всё равно возвращаются.


`models::projections` хранит first-angle DAG в `SavedView.provenance.projection_link`
(version 1). Активная ссылка — `parent`; `original_parent` остаётся только audit.
Метаданные проверяются при загрузке/сохранении Store: source identity, отсутствие
циклов и допустимая глубина. Создание и document events проверяют бумажные INSERT
transforms. Малый handle-free XDATA marker позволяет пропустить несвязанные правки
без декодирования Store.
MOVE родителя транзакционно переносит потомки; MOVE потомка ограничен свободной
осью. Scale/rotate/mirror/layout/nested transformations активной семьи отклоняются,
не подменяя сохранённые exact curves. Удалённый родитель даёт явный missing_parent.
Clipboard remap использует общую grammar и только подтверждённую карту реально
перенесённых видов; placeholder handles и audit никогда не становятся связями.
GUI вычисляет новую проекцию в прежнем bounded worker и применяет прежние
UID/revision/space/source guards. Frame completion исполняется в locale scope
выбранного интерфейса, включая закрытый менеджер.

## Инварианты перехода

1. Работающие команды и сохранённые DXF не удаляются до равноценной проверенной замены.
2. Изменение модели, видов, аннотаций и спецификации — одна транзакция с откатом при ошибке.
3. Нет циклов зависимостей и UI-зависимостей ниже UI-слоя.
4. Входные данные и бюджеты геометрии ограничены; неоднозначная ссылка не перепривязывается молча.
5. Нет собственного параметрического 3D-редактора, нового твердотельного ядра или замены рендерера.
6. Работа офлайн; облачный ИИ не обязателен.
7. Точная геометрия и редакции стандартов подтверждаются отдельными проверками, не названием профиля.
