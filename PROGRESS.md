# Выполнение CADCraftGOST_ROADMAP

## Правила учёта

Полный план: [ROADMAP.md](ROADMAP.md). Предыдущий семиэтапный план из `docs/gost-roadmap.md` не является приёмкой этой дорожной карты. Пункт отмечается выполненным только при наличии проверки актуального состояния. Непроверенные свойства и платформы не считаются готовыми.

## Предупреждение при экспорте изображения — 26.11.2026

- Команда `export` для PDF/SVG/PNG сообщает, что сохраняется внешний вид,
  а не редактируемые размеры, параметры инженерных знаков и связи.
- Предупреждение доступно в командной строке и JSON `associationWarning`.
- Сборка CLI прошла. Настоящий экспорт SVG вывел предупреждение;
  следующий экспорт DXF его не вывел. Файлы сохранены в proof.
- Общий пункт остаётся открытым: отдельные пути печати и DWG ещё не приняты.
- Общий путь `plot`/`exportpdf` теперь использует то же предупреждение,
  после успешного выпуска. CLI создал настоящий PDF GOST1 с полем
  `associationWarning` и сообщением; сборка прошла после исправления типа Result.
- `saveas`/`qsave` в графический формат также используют это предупреждение.
  Настоящий CLI `saveas` SVG вернул сообщение; следующий DXF — без него.
  Сборка CLI прошла; пути сохранены как `association-saveas.*`.

## Навигация без ложного устаревания — 26.11.2026

- При интеграционной проверке обнаружено: переход к замечанию меняет ревизию
  выделения/вида и ошибочно помечает собственный отчёт устаревшим.
- После успешной навигации сохраняется текущая ревизия; геометрия не меняется.
- Desktop build прошёл. Настоящий GUI выделил обе совпадающие LINE;
  прочитан `norm-navigation-revision-after.png`: предупреждения об устаревании нет,
  кнопка перехода остаётся доступной. GUI закрыт штатно.

## Адрес и подробности замечания — 26.11.2026

- Карточка показывает location; раскрываемое «Подробно» содержит исходный JSON
  именно этого замечания, включая actual/expected, без изменения кодов.
- Настоящий GUI: раскрыта незаполненная графа DESIGNATION на GOST1;
  прочитан `norm-finding-details-expanded.png`. Drawing.inspect не изменился.
- Прошли 19 тестов i18n (1 ignored), UI Clippy all-targets и desktop build.
  GUI закрыт штатно. Общая приёмка нормоконтроля остаётся открытой.

## Устаревший отчёт нормоконтроля — 26.11.2026

- Изменение ревизии документа помечает сохранённый отчёт устаревшим;
  переход к его объектам блокируется до повторного запуска проверки.
- Настоящий GUI: созданы совпадающие LINE, затем одна удалена при открытом
  отчёте. Прочитан `norm-stale-report.png`: предупреждение об устаревании.
- Кнопка повторной проверки убрала устаревание и изменила число предупреждений
  5→4; прочитан `norm-stale-report-refreshed.png`. Drawing.inspect не изменился.
- Прошли 19 тестов i18n (1 ignored), UI Clippy all-targets и desktop build.
  GUI закрыт штатно; полный нормативный охват не заявлен.

## Видимость неполного нормоконтроля — 26.11.2026

- В начале окна показаны фактические errors/warnings и выделено предупреждение
  при findingsTruncated=true; исходные статусы и JSON не изменяются.
- Настоящий MCP создал MINSERT 200×200: анализ сообщил неполноту и
  automaticChecksPassed=false. Сохранён `norm-incomplete-array.dxf`.
- Настоящий русский GUI прочитан: `norm-incomplete-warning-russian.png`;
  видны 0 ошибок, 6 предупреждений и жёлтое сообщение о неполной проверке.
- Кнопка экспорта GUI записала `norm-incomplete-gui.json`: он точно совпал с
  актуальным gost.check, включая manualChecks и findingsTruncated.
- Полный drawing.inspect не изменился. GUI закрыт штатно.
- Прошли 19 тестов i18n (1 ignored), UI clippy all-targets `-D warnings`
  и desktop build. Это улучшение представления, не расширение нормативного охвата.

## Нативный MCP: самостоятельная местная обработка — 26.11.2026

- Настоящий процесс `cadcraft-cli mcp` прошёл initialize и list_commands;
  без `--connect` запускается headless, отдельного флага `--headless` нет.
- Через tools/call выполнены создание и правка gost.treatment, Undo/Redo,
  чтение параметров, gost.check и сохранение `mcp-standalone-treatment.dxf`.
- Создание принимает parameters, правка — patch. Неподдерживаемое поле
  parameters при правке явно отклонено, затем использована опубликованная схема.
- Handle сохранился; текст 58...62 HRC после Undo и 40...50 HRC после Redo
  совпал с ожиданием. Отчёт сохраняет manual_review_required и manualChecks.
- Процесс штатно завершился после закрытия stdin; 3D-worker отключён.
  Это проверка одного самостоятельного сценария MCP, не приёмка всех API.

## Карточки обязательной ручной проверки — 26.11.2026

- В окне нормоконтроля выделены пять manualChecks; статусы «Ручная проверка»
  и «Не проверено» и базовые требования переведены на русский.
- Это представление существующих требований, не новые автоматические проверки.
  Непроверенные виды/подписи/печать не объявляются прошедшими проверку.
- Прошли 19 тестов i18n (1 ignored), UI clippy all-targets `-D warnings`
  и desktop build. Настоящий GUI прочитан: `manual-review-cards-all.png`,
  все пять карточек и итоговое предупреждение помещаются с переносом.
- Полный drawing.inspect и исходный gost.check JSON до/после идентичны.
  GUI закрыт штатно. Общая приёмка панели нормоконтроля остаётся открытой.

## Обычный интерфейс без ГОСТ — 26.11.2026

- Собран и запущен настоящий desktop с `cargo build -p cadcraft --no-default-features`.
- Прочитан `feature-disabled-native-ui.png`: обычные группы инструментов,
  модель и Layout1/Layout2; нет групп ГОСТ и автоматической рамки.
- Созданы LINE и CIRCLE; прошли Undo/Redo, сохранение
  `feature-disabled-native.dxf` и повторное открытие с точным совпадением entities.
- `gost.check` явно отсутствует: `unknown command`. GUI закрыт штатно.
- Восстановлена обычная сборка `cargo build -p cadcraft` с включённым ГОСТ.
- Приёмка выполнена на Linux; это вариант сборки, не runtime-переключатель.

## Приёмка редакторов сварки и резьбы — 26.11.2026

- Настоящий русский GUI: катет углового шва изменён 4→6 мм, длина условной
  резьбы M20×2,5 изменена 40→55 мм кнопками редактора свойств.
- Прочитаны `weld-editor-acceptance.png`, `weld-editor-input.png`,
  `thread-editor-acceptance.png`, `thread-editor-applied.png` в каталоге proof.
- У резьбы прошли Undo/Redo; handle сохранён. Независимый CLI повторно открыл
  `engineering-editors-gui.dxf`: все параметры обоих знаков совпали с GUI.
- CLI выпустил `engineering-editors-gui.pdf`; отдельная проверка этого PDF
  не проводилась. GUI закрыт штатно; 3D-worker отключён.
- Это приёмка редактирования двух видов знаков, не подтверждение соответствия
  выбранного сварного соединения или резьбы всем требованиям производства.

## Покрытие русского каталога — 26.11.2026

- Переведены 335 строк, отсутствовавших в отчёте `translation_gaps`: команды,
  меню, параметры, привязки и помеченные строки интерфейса.
- Отчёт после изменения: `ru: nothing missing`; это охват извлекаемых ключей,
  а не доказательство перевода всех динамических сообщений движка.
- В настоящем GUI дополнительно обнаружены и переведены пять названий вкладок
  параметров, не входивших в этот отчёт.
- Прошли 19 тестов i18n (1 ignored) и desktop build. Прочитаны screenshots
  `russian-catalog-command-list.png`, `russian-catalog-options-final.png`,
  `russian-catalog-save-options.png` в `target/coexistence/proof/`.
- Вкладки помещаются с переносом; настройки открытия/сохранения показываются
  по-русски. Полный drawing.inspect до/после просмотра идентичен. GUI закрыт штатно.
- Общая приёмка русификации остаётся открытой; 3D не затронут.

## Русские карточки нормоконтроля — 26.11.2026

- GUI переводит уровни error/warning/info и сообщения карточек через существующий
  каталог i18n. Добавлены переводы незаполненных граф, границ проверки текста,
  геометрии и итогового предупреждения об отсутствии сертификации.
- Коды и исходный JSON не изменяются. Непереведённые сообщения сохраняют исходный
  текст; общая русификация по-прежнему не завершена.
- i18n: 19 passed / 1 ignored; UI clippy all-targets `-D warnings` и desktop build
  прошли. В настоящем GUI прочитаны `norm-report-russian.png` и
  `norm-report-russian-expanded.png`: русские сообщения переносятся и помещаются.
- Полный drawing.inspect до/после идентичен. GUI закрыт штатно.

## Русские подписи редактора сочетаний — 26.11.2026

- Добавлены переводы заголовка, записи/сброса сочетаний, сообщения о конфликте
  и пояснения приоритета; также переведены заголовок меню видимости инструментов
  и команда перехода к замечанию нормоконтроля. ID команд не менялись.
- i18n: 19 passed / 1 ignored; desktop build прошёл.
- Настоящий русский GUI: прочитаны `gost-shortcuts-russian.png` и
  `gost-palette-visibility-russian.png`; заголовки и пояснения помещаются.
  Окно закрыто штатно. Общая русификация ещё не завершена.

## Приёмка настройки горячих клавиш — 26.11.2026

- Переиспользован существующий keys.rs, новый механизм назначений не добавлялся.
- GUI 18093: фильтр gost.check, кнопка записи, реальное Alt+F8. Сочетание открыло
  окно нормоконтроля; полный drawing.inspect до/после вызова одинаков.
- Отдельный конфиг `target/coexistence/proof/shortcuts-config-18093`: после штатного
  выхода/перезапуска Alt+F8 сохранилось и снова открыло проверку ГОСТ.
- JSON-форма ui.shortcuts: перенос Alt+F8 на gost.sheet сообщил прежнего владельца
  gost.check и снял его сочетание; reset:true вернул пустую карту переопределений.
- Прочитаны screenshots `gost-shortcuts-assigned.png`, `gost-shortcuts-triggered.png`,
  `gost-shortcuts-reopened-trigger.png`. Оба GUI закрыты штатно.
- Английские подписи части редактора сочетаний отмечены наблюдением; общий пункт
  русификации этим не закрывается. Настройка проверена на Linux, не на macOS/Windows.

## Защита редактора инженерных знаков — 26.11.2026

- В существующем редакторе marks.rs применён общий Editor: смена ревизии/выделения
  перечитывает чистые параметры, изменённый черновик получает конфликт и не применяется.
  После Undo выделение снимается: устаревшая цель редактирования сбрасывается.
- Два регрессионных теста прошли: внешняя правка/Undo/повторный выбор и конфликт
  изменённого черновика. UI clippy all-targets `-D warnings` и desktop build прошли.
- Настоящий русский GUI 18092: окно перечитало Ra 3,2 → 6,3; затем конфликтующий
  черновик остался видимым при Ra 25 в документе. «Применить» стало неактивным;
  клик по нему сохранил полный drawing.inspect неизменным.
- После закрытия/открытия окно получило Ra 25; флаг всех поверхностей успешно
  применён кнопкой. Undo/Redo и независимое открытие GUI-DXF подтвердили параметры.
- Прочитаны screenshots `symbol-editor-initial.png`, `symbol-editor-refreshed.png`,
  `symbol-editor-conflict-settled.png`, `symbol-editor-reopened.png` в каталоге proof.
  GUI закрыт штатно. Общая приёмка всех инженерных обозначений ещё не объявлена.

## Удаление товарных знаков upstream — 26.11.2026

- Удалены четыре оставшихся PNG логотипов и знаков ArtCraft из `docs/brand/`.
  Лицензия этого каталога, строки 30–36, требует удаления знаков из форка.
- Поиск имён ArtCraft logo/mark после удаления не нашёл ссылок. Проверены отсутствие
  всех четырёх файлов и сохранность LICENSE-brand.txt, LICENSE-MIT, LICENSE-APACHE,
  NOTICE и ATTRIBUTION. Неиспользуемые изображения не заменялись новой геометрией.
- ATTRIBUTION больше не перечисляет удалённые изображения как поставляемые ресурсы;
  исходные авторство и лицензии не удалялись.

## Панель инструментов самостоятельного 2D — 26.11.2026

- Добавлены три группы ГОСТ в существующую панель Черчение: 21 команда листов,
  обозначений и документации; без новой системы диспетчеризации и без 3D-команд.
- Русский GUI 18091: кнопки листа, местной обработки и каталога материалов открыли
  соответствующие диалоги. Прочитаны screenshots `gost-palette*.png` в
  `target/coexistence/proof/`, включая скрытую кнопку листа и меню видимости.
- Native entities до/после одинаковы. Выделение рамки изменилось при закрытии
  popup кликом по холсту; полное равенство drawing.inspect не заявляется.
- Проверки: i18n 19 passed / 1 ignored; UI clippy all-targets с `-D warnings`,
  cargo check UI `--no-default-features` и desktop build прошли. GUI закрыт штатно.
- Общая приёмка самостоятельного 2D остаётся открытой; 3D не возобновлялся.

## Исходная точка — 19.11.2026

- Сохранённая реализация: `35cfa991f309661891adecf4b4ee44c72bc47cc1`.
- Резервная ветка: `backup/pre-modular-gost-20261119`; рабочая: `roadmap/modular-alpha-20261119`.
- Оригинальный репозиторий добавлен как `upstream`: `https://github.com/storytold/cadcraft.git`.
- Получен `upstream/main` на `a770fa5a5e5f9d4ffe4dc0f60db5eacb6665c980`.
- Общий предок: `11d66cc3cd6a3676aad79401c9d390f3ccbf3aa7`; 3 коммита форка и 2 новых upstream-коммита. Автоматическое слияние не выполнялось.
- Изменения форка относительно общего предка: 92 файла, +13020/−329 строк; полный список получен через `git diff --name-status BASE HEAD` до переработки.
- Полный исходный `cargo xtask ci` завершён после исправления выявленных регрессий; результаты ниже.
- Аудит реализации и исследование публичных модулей SolidCraft/SolidCore выполнены; рабочий изолированный прототип проверен отдельно.

## Известные границы исходной реализации

- Собственные многогранные `gost.solid`/`gost.projection` не заменяют точное B-Rep-ядро SolidCraft. Работающие команды сохраняются до проверенной равноценной замены.
- ГОСТ-команды, нормы, спецификации и многогранные виды перенесены в независимые engine-модули `extensions/*`; UI использует отдельный compile-time реестр. Отключённая сборка проверена через реальные DXF/Undo-сценарии, native GUI и CLI/desktop/web compilation.
- Точные STEP/IGES-модели, аналитические силуэты, сборки SolidCraft и ссылки на точную геометрию ещё не приняты.
- Сборки на Windows/macOS, установщики рядом с CADCraft и собственный Alpha-релиз ещё не приняты.
- Наличие тестов предыдущей реализации не подтверждает прохождение полного набора на текущем состоянии.

## Следующая проверка

Завершить удаление фирменных ресурсов и приёмку собственного канала обновлений/пакетов. Затем подключить точный SolidCraft worker к пользовательскому приложению; отдельный worker-прототип не закрывает этот этап.

## Проверки и исправления исходного аудита

- Полный `cargo xtask ci` выявил три ошибки Clippy в тестовых целях: ненужное копирование сетки, неиспользуемый импорт веб-теста и чрезмерно сложный тест листа. Копирование и импорт удалены; тест разделён на проверку бумажных единиц и геометрию формы. Форматирование и полный Clippy после исправления прошли.
- Полный workspace-прогон выявил 185 отказов до прерывания: основная общая причина — продуктовый ГОСТ-пресет был встроен в низкоуровневые `Session::new`/`new_drawing`, меняя чужие слои, handles, стили и Layout1/Layout2. Нативные конструкторы восстановлены; desktop/web/CLI/MCP явно выбирают `extensions::session`/`new_session`. Удалена временная тестовая обёртка вместо массового ослабления проверок.
- Исходный аудит: [gost-baseline-audit.md](docs/gost-baseline-audit.md). Зафиксировано 14 конкретных регрессий, не заглушки; ограничения сеточного 3D не выдаются за точный STEP/B-Rep.
- Проверено `cargo test --locked -p cadcraft-geom --lib drafting3d`: **9 пройдено**. Разрезы через существующие рёбра, большие координаты и тонкие сечения, миллиметровое перекрытие длинного ребра и отказ на NaN/Inf публичного базиса.
- Проверено `cargo test --locked -p cadcraft-engine --lib cmd::gost`: **88 пройдено**. Добавлены сценарии коллизий блоков при вставке между документами (включая старые именованные блоки), удаления первой рамки, атомарного отказа на сдвиг/частичное удаление страниц спецификации, копирования вида с размером и DXF-перестроения, скрытых диагоналей POLYFACE и запрета молчаливой смены листа существующего вида.
- F1–F9 подтверждены указанными проверками. F10–F14 дополнительно проверены в настоящем Linux GUI: повторное изменение тела 40→50 сохраняет IDs 1–8; изменение положения позиции сохраняет владельца; лист существующего вида недоступен; смена выделенного вида обновляет редактор, конфликт черновика блокирует применение, повторное открытие загружает актуальную редакцию. После независимого листа формы 2а настоящая кнопка выпуска создаёт первый автоматический лист формы 1 и сохраняет TITLE/MATERIAL/ORG. [Результаты и хеши снимков](tests/benchmarks/gost-ui-audit-20261119.json).
- Инвентаризация: [32 зарегистрированные команды ГОСТ](docs/gost-inventory.md).
- Исходные измерения: [JSON](tests/benchmarks/pre-modular-20261119.json), по 5 запусков целого CLI-процесса. Медианы: sample-open **2,98 мс**, sample-normcontrol **5,65 мс**, box-isometric **4,53 мс**. Наблюдаемый максимум RSS дочерних CLI-процессов — **39812 КиБ**. Это не время отдельного геометрического алгоритма и не проверка крупных сборок.
- Исследование SolidCraft/SolidCore: [точные API, лицензии и ограничения](docs/solidcraft-reuse.md), ревизия `c5f47e501169c7f0f9e8191b2541e689e2f018e8`. Стоковый drawing snapshot аппроксимирует некруговые коники; рабочий изолированный прототип подтвердил возможность использовать публичный HLR API без переноса GUI.
- В новых редакторах устранены три production-`expect`: отсутствие документа обрабатывается через `Option` и штатное окно «нет чертежа». Исправлены реальные предусловия GUI-тестов, владение egui texture deltas и индексация объектных координат. Устаревшие проверки строк бренда/storage-ключа удалены, а MCP проверяет неизменность всего документа после отвергнутых вызовов.
- Изолированный прототип `tools/solidcraft-bridge`: **8 тестов пройдено** (`--locked --all-targets`), форматирование и Clippy `-D warnings` прошли. Реальный STEP-цилиндр сохраняет рациональные коники наклонной проекции и численно проверенные объём/площадь; проверены STEP в сантиметрах, IGES-параллелепипед, fingerprint исходника, ограничения путей/файлов и настоящий JSON-RPC-процесс. Это основание для отдельного native worker, но не готовый Bridge в приложении: отсутствуют `.sc`, 3D-просмотр, материалы и устойчивое сопоставление топологии между редакциями.
- **Этап 0 принят на Linux:** полный `cargo xtask ci` прошёл все 7 шагов — fmt, Clippy, workspace-тесты с doctests, i18n, assets, layers, WASM. **3983 пройдено, 0 отказов, 26 исходно игнорируемых сценариев**; 143 тестовые цели. [Машиночитаемый результат](tests/benchmarks/ci-baseline-20261119.json). F1–F14 исправлены, работающие ГОСТ-команды сохранены.
- Ограничения gate: WASM имеет 4 предупреждения dead-code; i18n — отчёт о пробелах, в русском словаре ещё **346 English fallback-строк**. Ни игнорируемые тесты, ни полная русификация, ни Windows/macOS этим прогоном не приняты.

## Этап 1 — модульное подключение

- Созданы неизменяемые engine-дескрипторы `Extension`, заимствованные события `DocumentChange`, overrides нативных команд и точные пары COPY. Существующие guard/Undo владеют всей транзакцией; бизнес-модули не управляют отдельной историей.
- Вынесены оформление ГОСТ, спецификации, геометрический нормоконтроль и Drawing Extension; старые `cmd/gost*` удалены переносом, без re-export-совместимости. UI-диалоги физически перенесены из native managers и подключаются таблицей command/name/render.
- Cargo feature `gost` явно передаётся шестью пакетами; отключение исключает команды, callbacks и GUI. В CI добавлен восьмой шаг `extensions`: настоящие LINE/COPY/Undo, будущие XDATA через DXF и feature-off CLI/desktop/web.
- **Этап 1 принят на Linux:** полный `cargo xtask ci` прошёл все **8 шагов**. Основной набор: **3983 пройдено, 26 исходно ignored**; дополнительно **2 feature-off DXF/Undo-теста** и проверки CLI/desktop/web без расширений. Старые GOST-модули не компилируются при отключении feature.
- Настоящий GUI обоих режимов проверен: включённые команды меню открывают перенесённые окна и создают тело/вид; отключённая сборка показывает Layout1/Layout2 и нативные стили, чертит LINE на слое 0 и отменяет её. [Результаты, геометрия и хеши снимков](tests/benchmarks/modular-extensions-20261119.json).

## Этап 2 — совместимость с upstream

- `scripts/check-upstream.sh` получает upstream, проверяет merge tree и запускает полный gate только во временном detached worktree. При конфликте или ошибке возвращает ненулевой код; ни один путь не коммитит, не продвигает и не отправляет текущую ветку.
- **Настоящий кандидат проверен:** `7fe3b9e` + upstream `a770fa5` объединились без конфликтов; прошли все **8 gate**, суммарно **4060 успешных тестов** (включая feature-off), **26 ignored**, 156 test targets. Upstream не принят автоматически. [Результат](tests/benchmarks/upstream-compatibility-20261119.json).
- CI/upstream/release YAML прошли `actionlint v1.7.12`; удалённого запуска Actions на момент проверки API ещё не было. Определены Linux/Windows/macOS gate и блокировка упаковки до acceptance; публикация отключена.
- Сохранена локальная стабильная ветка `stable/modular-20261119`; ревизии, ручное принятие и недеструктивный откат описаны в [docs/releasing.md](docs/releasing.md).
- Реальная пост-проверка выявила отдельную регрессию: общий target переиспользовал `xtask` с `CARGO_MANIFEST_DIR` удалённого кандидата. Исправлено: стабильный source-path, отдельный candidate target и run lock. Два Unix regression-теста используют настоящие локальные Git/Cargo-проекты: повторный успешный кандидат, merge-конфликт и реальная ошибка Rust-компиляции; caller продолжает читать свои файлы после удаления кандидата. Оба теста и Clippy прошли; root `assets` восстановлен и подтвердил 27 атрибутированных assets.

## Изоляция desktop-настроек

- Обнаружено по настоящему GUI: новый `CADCRAFT_CONFIG_DIR` изолировал workspace/логи, но eframe продолжал читать глобальный `app.ron`; оттуда попадали старые профиль и путь восстановления.
- Host теперь задаёт `persistence_path` явно. Пустой override получает приватный временный store с RAII-удалением вместо глобального профиля.
- **Проверено:** 70 desktop-тестов, Clippy `-D warnings`, desktop build. Настоящие отдельные GUI A/B сохранили разные темы и восстановили их после перезапуска. Временная light-сессия не изменила следующую временную dark-сессию; выбранные глобальные файлы не изменились, временный каталог удалился. Окна и отсутствие постороннего recovery проверены снимками.
- Доказательства: [settings-isolation-20261119.json](tests/benchmarks/settings-isolation-20261119.json). Windows/macOS и установка рядом с оригинальным executable пока не приняты.

## Продолжение — 21.11.2026

- По прямому запросу владельца `main` отправлен через SSH: сначала `74889621`,
  затем проверенный cache-fix `e1452557`. Force-push и замена пользовательских
  настроек remote не выполнялись.
- [Удалённый CI для `74889621`](https://github.com/mikiway902/russian-cadcraft/actions/runs/44897897118):
  Ubuntu 24.04 и Windows gate прошли; macOS gate завершился ошибкой, точная
  причина пока недоступна (API logs требует token, browser relay недоступен).
  Это не успешная приёмка трёх ОС и не проверка последующих ревизий.
- Создан каталог 18 нормативных семейств, 88 извлечённых правил и профиль
  `rf-2026-v1`. Источники, даты, поправки, будущие редакции и непроверенные
  официальные тексты разделены явно. Наличие правила в каталоге не означает его
  реализацию; все 18 нормативных acceptance-пунктов остаются открытыми.
- Добавлены API `gost.profile`, `gost.standards`, document-owned XRECORD,
  алфавит обозначений и связь их высоты с размерным текстом. Исправлена потеря
  профиля при DXF reopen: неизвестный `CADCRAFT*` key не считается автоматически
  моделируемой native записью. Проверка repeated reopen/Undo/Redo прошла.
- **101 engine extension-тест пройден.** После этого удалены оставшиеся
  production-`expect` из factory и lineweight conversions; Clippy engine/UI/IO
  all-targets прошёл. Typed policy и исходная identity-запись генерируются при
  сборке, неверный bundle отклоняется с понятной ошибкой; feature-off не читает
  policy. Проверены настоящий build-script на валидном bundle, отказ с exit 1
  на отдельном неполном fixture и успешный feature-off для того же fixture.
- Полный root gate выявил два настоящих i18n отказа: повторный русский ключ и
  два непереведённых китайских command labels. Исправлены; повторный gate прошёл
  все **8 шагов, 4005 тестов, 0 отказов, 26 ignored, 157 result-suites**.
  Остались 346 русских English fallback-строк и 4 исходных WASM dead-code warning.
  [Точные границы и результаты](tests/benchmarks/ci-profiles-bridge-20261121.json).
  Последующие точечные изменения CLI argv и Arc-кэша GUI проверяются отдельно.
- **SolidCraft worker: 12 тестов пройдено**, включая STEP/IGES, native JSON и
  контейнер, точное размещение сборки/свойства, испорченный authoritative blob,
  атомарность отказов и настоящий bounded JSON-RPC. Clippy all-targets прошёл.
  Лицензия embedded upstream Liberation Sans сохранена отдельно.
- **Настоящий host-client smoke:** native цилиндр R5 × 20 мм — объём
  `1570.7963267948958` мм³; наклонная проекция содержит 10 rational conic segments
  и `analytic_complete:true`; remote error не уничтожает модель, изменение
  файла обнаружено. Временные smoke-программы удалены.
- **Точный native curve adapter: 3 теста пройдены** — rational midpoint/weights,
  signed arcs и near-full gaps, malformed/nonfinite/oversized rejection.
  Подключение worker к пользовательскому документу, preview и persistent
  topology matching ещё не выполнены.
- End-to-end proof `Client → exact Seg2 → native SPLINE/LINE → DXF → reopen`
  прошёл для того же цилиндра: 10 рациональных квадратичных сплайнов, максимальная
  ошибка выборочных точек DXF **0 мм**, невязка аналитического уравнения эллипсов
  **1,9984·10⁻¹⁵**. Native render повторно открытого DXF просмотрен.
  [Результаты и ограничения](tests/benchmarks/exact-model-bridge-20261121.json).
- При подготовке Linux-пакетов найдена неверная исходная декларация glibc:
  ELF этой Fedora-сборки требует `GLIBC_2.44`, а DEB объявлял `>=2.35`.
  Packaging теперь извлекает минимум из реальных staged ELF для DEB/RPM.
  DEB/RPM пересобраны; их control/requires действительно содержат минимум 2.44.
- Настоящие official CADCraft 0.20.1 и упакованный CADCraftGOST запущены
  одновременно с общими XDG roots, без `CADCRAFT_CONFIG_DIR`: original сохранил
  light-тему, fork использовал dark. RPM не имеют общих недиректориальных
  путей; совпадают только общие системные каталоги icons/mime.
- В настоящем GUI профиль открытого original DXF был `legacy-unversioned`;
  реальная кнопка Apply выбрала `rf-2026-v1`, Undo/Redo восстановили оба состояния,
  сохранённый DXF после reopen сохранил выбор и исходную окружность R5 в (34,71).
  После закрытия original его файлы настроек/данных остались побайтно неизменными
  при последующем save/exit форка. Раннее сравнение при работающем original
  не было однозначным: original сам сохранил recentFiles после reopen.
  [Протокол приёмки и ограничения](tests/benchmarks/linux-coexistence-profile-20261121.json).
- Созданы все четыре локальных Linux-формата и zsync, appstream validation прошёл.
  DEB и RPM действительно объявляют минимум glibc 2.44; AppImage указывает собственный
  GitHub zsync channel. Это не системная установка RPM/DEB, не обновление готового
  релиза и не переносимая Ubuntu 22.04 сборка.
- Packaging smoke выявил второй CLI branding-дефект: `--version` уже был правильным,
  но parser оставлял `Usage: cadcraft-cli`. Оба argv пути используют `identity::CLI_BINARY`.
  Два help-теста, all-targets Clippy, release build и повторная упаковка прошли;
  настоящий установленный CLI показывает canonical argv в main/run/convert help,
  включая ошибочный `--script` без значения перед `--help`.
- Неизменяемые данные диалога норм разделяются через `Arc`, без глубокого копирования
  каждый кадр. В пересобранном AppImage восстановились dark theme и `rf-2026-v1`;
  настоящий диалог и нажатие Reload проверены визуально. All-targets Clippy прошёл.
- Настоящий собственный updater завершил запрос: branded CADCraftGOST dialog сообщил,
  что новой версии нет. Это проверка канала и UI, не установка обновления.
- Изучены публичные функции КОМПАС-3D: связанные виды/размеры/оси,
  местные разрезы и исключения штриховки, спецификации/позиции и реквизиты.
  [Сопоставление с roadmap и проверяемые критерии](docs/kompas-comparison.md).
  Закрытые шрифты, код и UI-ресурсы КОМПАС не переносились.
- Удалены четыре SVG марки ArtCraft. Четыре PNG ещё остаются:
  read/grep не возвращают snapshot tag для binary, обязательный для edit REM;
  дефект инструментов зарегистрирован. Удаление всего бренда не отмечено готовым.

## Связанные native-модели — продолжение 21.11.2026

- Desktop/CLI теперь подключают настоящие load/view/preview/status hooks.
  Данные источника и frozen native curves сохраняются в DXF; mesh для просмотра
  остаётся временным и не используется для измерений.
- Реальный CLI импортировал `.sc`, STEP-цилиндр и IGES-параллелепипед; объёмы
  соответственно `1570.7963267948958`, `1570.7963267948971`, `6000` мм³.
  Изометрические виды содержат 11, 11 и 12 редактируемых native curves.
  Reopen native DXF сохранил fingerprint, view handle, basis и quality.
- Настоящий GUI импортировал native цилиндр, показал upstream display mesh
  (544 triangles, 346 vertices); drag действительно изменил orbit.
  Во время import/view control inspect отвечал примерно за 5–7 мс.
- Default Front первоначально отказал: upstream сообщил два uncertain pieces,
  оба covered уже видимыми линиями. Исправление исключает только такие duplicates
  по явному coverage contract; raw `analytic_complete:false`, оба uncertainty
  и provenance остаются сохранены. Регрессия covered/uncovered пройдена.
  Настоящая кнопка создала Front без `accept_incomplete`, Undo/Redo дали 0/1 вид.
- Визуальная проверка выявила пересечение default GUI точки `[50,50]` с основной
  надписью. GUI приведён к существующей engine точке `[50,100]`; это не автоматическая
  компоновка произвольных видов или подбор масштаба, они ещё требуют реализации.
- Изменение высоты native цилиндра 20 → 30 мм при том же размере файла 787 bytes
  обнаружено по SHA. Новая проекция отказала с `stale_source`; refresh дал ревизию 2
  и оставил прежний view `18D` frozen/stale. Undo вернул всю прежнюю model record,
  Redo повторил refresh. Этот smoke использовал отдельный mutable fixture.
- Реальные кнопки менеджера также импортировали STEP и IGES; обе 3D-поверхности
  просмотрены, DXF с двумя model records сохранён (68361 bytes).
  Staged debug CLI нашёл sibling worker при удалённой `CADCRAFTGOST_MODEL_WORKER`,
  создал 8 native entities Front и сохранил DXF 79842 bytes.
  [Протокол и границы](tests/benchmarks/native-model-host-20261121.json).
- Пакеты Linux включают настоящий sibling worker и полные third-party notices.
  Staged release worker выполнил native load/preview; финальные host binaries
  после подключения менеджера ещё нуждаются в повторной release-упаковке.
- Проверка `cargo xtask i18n` запустила workspace ignored-test inventory и
  достигла timeout 120 s; этот запуск не считается успешным gate.
  Новый полный root gate и clipboard/native-reference проверки ещё не приняты.
- Standalone worker прошёл **19 тестов** (6 suites) и all-targets Clippy.
  Проверены реальные upstream named edges, exact arc-length fractions,
  свежая worker-сессия после изменения extrusion distance с rotated/repeated
  placements и явная потеря unverified/neutral references.
  Настоящий stdio `v1.references`/`v1.resolve_point` для native цилиндра вернул
  verified edge и exact point; worker завершился с exit 0 и пустым stderr.
  Compile timeout 900 s и первоначальный неверный import исправлены/учтены;
  успешный запуск после этого выполнен с deadline 1800 s.
- Протокол `cadcraft-model-worker/1` и `cadcraft-references/1` принят в границах
  опубликованной схемы/лимитов. Это не приёмка полной ассоциативности host-размеров:
  `.sc` не содержит UUID, проверенная межревизионная связь ограничена тем же
  canonical path и документом с разрешённым literal size/distance edit.
  Другие перестроения не подбираются по похожей геометрии.
- Новый root gate включает standalone worker девятым шагом (`cargo xtask models`).
  Десять clipboard consumer regressions прошли; Clippy затем выявил wildcard import
  и clone-on-Copy. После сужения imports потребовались явные imports в тестах;
  полный gate повторяется только после исправления этих compile failures.
- Remote `839343c7` Packaging lint: Linux lint прошёл, Windows MSI fixture step
  отказал. Публичная аннотация содержит только exit 1, logs API вернул 403.
  В fixture script добавлен diagnostic trap с экранированием `%`/CR/LF.
  Настоящий PowerShell 7.7.0 разобрал script и выполнил его trap на ошибке:
  exit 1 и корректная GitHub error annotation. Это не MSI runtime-проверка
  и не устранение пока неизвестной причины Windows отказа.
- Полный root запуск после imports прошёл native workspace-тесты и doctests:
  **4029 passed, 0 failed, 26 ignored, 145 result-suites**; i18n inventory выполнен.
  На WASM выявлены два невыводимых типа `channel()` в native-only ветках.
  Каналы теперь создаются только в native cfg-блоках, без ненужной аллокации в web.
  WASM и полный девятишаговый gate проверяются после исправления.
- Дополнительный настоящий `.sc` — полый ступенчатый вал: Ø20 × 100 мм,
  центральная ступень Ø30 × 40 мм на z=30…70 и сквозное Ø6.
  Exact boolean evaluation дал один body, объём `14100π` мм³ и площадь `3432π` мм²
  с невязками менее `1e-6`, центр масс z=50 мм и bbox ±15 × 0…100 мм.
  Изометрия полностью analytic; top имеет только covered uncertainty.
  **Front имеет 4 uncovered uncertain pieces**: обычный host CLI правильно
  отказал с exit 1, не выдал вид за точный. Этот эталон ещё не принят;
  причина HLR и полная инженерная приёмка остаются открытыми.
- После WASM fix отдельный WASM check прошёл (4 прежних upstream warnings).
  Следующий полный native gate выявил недетерминированный timing-test:
  16× groups дали 81,2× wall time (`18,75 ms → 1,522 s`) в параллельном IO suite.
  Повторного запуска «для подтверждения» не было. Reader уже использует hash index
  для имён и memo для dictionary headers; производственный parser не подменён.
  Вместо отношения wall time проверяется реальная работа reader на тех же
  2500/40000 groups: thread-local test-only счётчик посещений header/dictionary tags,
  линейный бюджет и сохранность всех anonymous groups. В production счётчика нет.
  Существующий 20k mixed-case/member roundtrip test сохранён.
- Исходник вала сохранён в `tests/fixtures/models/stepped-shaft.sc`, математический
  эталон/допуски и конкретные unresolved intervals —
  [воспроизводимый benchmark](tests/benchmarks/stepped-shaft-20261121.json).
  Эталон не помечен принятым и не заменён простым цилиндром ради успешного gate.
- Финальный `cargo xtask ci` прошёл **все 9 gate**: native workspace/doctests
  **4029 passed**, feature-off **2 passed**, standalone worker **19 passed**;
  0 failed, 26 прежних ignored. I18n inventory прошёл отдельно; RU всё ещё
  содержит 346 English fallbacks. Сохранились 4 прежних WASM warnings.
  Deterministic parser-work regression также прошёл отдельным запуском.
- Release desktop/CLI и man/completions собраны. STEP, IGES в границах ядра,
  native load, полные сохранённые metadata/assembly placements, SHA change detection
  и read-only 3D preview приняты по проверенным сценариям; этап 4 завершён.
  Это не закрывает точный HLR для всех моделей, ассоциативное перестроение,
  все новые ГОСТ-профили или кроссплатформенную установку.
- Все четыре Linux-пакета и zsync пересобраны с финальными host/worker binaries.
  Packaged CLI без worker override импортировал native `.sc`, создал Front из
  8 native entities и повторно открыл DXF с прежним fingerprint/raw quality.
  Неверный smoke argv `run --open` исправлен на документированный positional FILE;
  успешный import/view не повторялся для подтверждения.
- Настоящая кнопка packaged GUI создала второй Front с default `[50,100]`,
  `accept_incomplete:false`, без пересечения основной надписи в проверенном fixture.
  Сохранённый DXF — 92737 bytes; GUI завершился с exit 0.
  [SHA-256 артефактов и финальный runtime proof](tests/benchmarks/native-model-release-20261121.json).
  Это не системная установка/удаление RPM/DEB и не публикация Alpha.
- `96b356a5` отправлен в `main` по запросу владельца. Новый Packaging lint
  [44932592674](https://github.com/mikiway902/russian-cadcraft/actions/runs/44932592674)
  прошёл Linux lint, но diagnostic trap показал: MSI build завершился,
  отказал отдельный `check-install-policy.ps1` для x64. Его собственная причина
  не наследуется через exit code нового PowerShell process; добавлена такая же
  escaped error annotation в дочерний checker. Его AST и настоящий trap
  проверены PowerShell 7.7.0; Windows COM/MSI здесь не запускался.
- `3c6b7f0b` также отправлен в `main`. [Windows policy run 44933550712](https://github.com/mikiway902/russian-cadcraft/actions/runs/44933550712)
  теперь показал точную причину: сравнение всего `Directory.DefaultDir` с именем каталога.
  Согласно [формату MSI](https://learn.microsoft.com/en-us/windows/win32/msi/directory-table),
  это `short|long:source`, а не только destination name. Checker выделяет target long name;
  запрет установки в оригинальный каталог не ослаблен. PowerShell 7.7.0 выполнил
  настоящий AST проверки: 10 positive/negative target/source/alias cases прошли.
  Повторная проверка Windows COM/MSI выполняется только соответствующим Actions job.
- После push `597d4ccd` [Packaging lint 44934551690](https://github.com/mikiway902/russian-cadcraft/actions/runs/44934551690)
  прошёл, включая настоящий Windows MSI policy job. В [CI 44934551666](https://github.com/mikiway902/russian-cadcraft/actions/runs/44934551666)
  Windows и Ubuntu gate прошли; macOS gate отказал, точная причина пока недоступна:
  публичный Jobs API показывает лишь exit 1, logs требуют token. В command wrapper
  добавлен escaped bounded failure context в публичные annotations, без подавления
  exit status. Настоящий workflow shell block проверен с exit 0/37 и `%`/CR/LF.

## Точные привязки и разрезы — продолжение 22.11.2026

- Принят отдельный пункт «Связать чертёж с исходной 3D-моделью»: сохранены
  canonical source path, SHA/bytes, локальная ревизия, metadata, view parameters
  и provenance. Реальные native/STEP/IGES сценарии сохранения/открытия уже проверены;
  теперь native dimension также прошёл GUI → DXF → CLI reopen с точным audit.
  Это **57/172** принятых пунктов, **115** остаются открытыми.
- Реальная GUI-кнопка загрузила upstream edge tokens и создала native DIMENSION:
  source length **20 мм**, paper length **10 мм**, масштаб **1:2**.
  MOVE вида перепроецировал размер; Undo восстановил геометрию.
  Refresh пометил frozen размер `?` и убрал актуальное measurement;
  Undo refresh восстановил resolved. DXF 85934 bytes повторно открылся CLI,
  сохранив точные anchors и audit. `gost.check` не сообщил ложное
  `dimension.preset.linear_factor`.
  [Доказательства и пределы проверки](tests/benchmarks/native-model-dimensions-20261122.json).
- До начала exact-HATCH cutover прошли 25 model engine regressions,
  8 host validation tests, all-target Clippy engine/IO/UI и сборка desktop/CLI.
  Новые controls русифицированы; остаются 346 прежних English fallbacks.
  Автоматическая B-Rep-перестройка и radial/angular native anchors ещё не приняты.
- Worker `v1.section` использует настоящий half-space boolean и возвращает exact
  cap loops/holes с result-local topology и явной картой source/result bodies.
  Первый запуск обнаружил потерю крышки при слиянии с исходной копланарной гранью.
  Исправление вычитает исходные копланарные области публичным exact planar boolean;
  не удаляет весь merged face по одному history tag. После исправления прошли
  **8 section regressions**, **3 supervised transport tests**, all-target Clippy.
  Ordinary worker geometry/native tests до этого прошли без изменения поведения.
- Host HATCH cutover прошёл отдельную проверку: **23 IO HATCH**, **18 render HATCH**,
  **64 engine HATCH**, **25 model**, **37 spline** cases — всего 167 узких проверок.
  All-target workspace Clippy прошёл; после последних изменений повторно проверены
  затронутые doc/IO/engine targets. Feature-off: 2 regressions и CLI/desktop/web
  checks; WASM прошёл с четырьмя прежними dead-code warnings. Desktop/CLI собраны.
- HATCH хранит native line/arc/ellipse/rational SPLINE edge paths, а не sampled
  vertices. Checked clockwise ellipse angles, NURBS weights/knots, holes,
  nonuniform transforms и legacy bulge → ellipse. Старый тест подмены degree 12
  на degree 10 заменён проверкой сохранения исходной кривой и отказа при missing knots.
  Recreate boundary сохраняет native SPLINE/LINE; Undo и отказ на потере elevated
  spline plane проверены без оставшейся частичной геометрии.
- Настоящий CLI прочитал синтетический ellipse/bore/rational-island HATCH,
  измерил **147.65485463748368 мм²** (эталон `47*pi`, spline area numerical),
  сохранил DXF **18723 bytes**. GUI повторно открыл его: три edge loops `[1,1,4]`,
  без polygon vertices; отверстие осталось незаполненным, островок — видимым.
  [Runtime proof и пределы AREA](tests/benchmarks/native-hatch-boundaries-20261122.json).
- Приёмка one-plane section host/UI описана ниже. Stepped-shaft Front uncertainty,
  полная ассоциативная перестройка и полный ГОСТ не объявлены подтверждёнными
  этими частными сценариями.
- CI `44948553629` на `0a36ff2a93` дал конкретную причину macOS failure:
  `usage::non_unicode_output_names` требовал успеха для raw non-UTF-8 имени,
  хотя файловая система вернула `Illegal byte sequence (os error 92)`.
  Контракт теперь проверяет способность самой файловой системы: сохранение raw
  имени при поддержке либо exit 1 при отказе, без создания lossy Unicode-замены.
  Linux: existing regression прошёл для DXF/SVG/DWG; fmt, CLI all-target Clippy
  и JSON schema parse прошли. Новый macOS run ещё не подтверждён.
- Полный локальный `cargo xtask ci` завершён: **все 9 gates прошли**
  (fmt, workspace Clippy, tests, i18n, assets, layers, WASM, extensions, models).
  В models gate прошли все **27 worker cases**, включая 8 exact-section и
  3 supervised-transport cases. Изменённый CLI filename contract отдельно прошёл
  узкую проверку после правки; успешный локальный gate не заменяет macOS runtime.
- Проверен отдельный upstream HLR candidate `2efc54c2c01b515bb30d7266518e9239bcd093c9`
  (переход HLR на SolidCore). Dependency review: 128 name/version/license pairs
  совпали с принятой closure; изменились 18 git sources. Изолированная locked
  debug-сборка worker прошла. На неизменном stepped-shaft SHA `94344e28…7039`
  реальный stdio load/Front дал прежние **20 uncertain / 4 uncovered**:
  таблица кривых и exact source measures совпали с production. Кандидат не принят;
  production pin и строгий отказ default Front не изменены.

## Точный простой разрез — приёмка host/UI 22.11.2026

- `model_section` DTO и bounded decoder сохраняют directed native cap loops,
  исходный/result-local body mapping, отверстия и boolean recognition provenance.
  ModelHooks.section использует прежний supervised session pool и SHA guards;
  ordinary view/reference поведение не подменяется.
- Engine создаёт HATCH overlay с бумажным шагом 3 мм и сохраняет plane/side/audit.
  Empty и no-intersection возвращаются явно без мутации. Paper-style marker
  запрещает generic и nested scale/rotate/mirror; MOVE/COPY/Undo остаются доступны.
  Exact source dimensions отказывают на удалённых телах и точках вне kept side.
- Узкие проверки: **9 IO section**, **3 IO projection**, **36 engine model**
  cases прошли. Исправлены test import `PolyVertex` и Clippy `is_multiple_of`;
  doc/IO/engine/UI all-target Clippy, fmt, i18n и debug CLI/desktop build прошли.
  Русских fallback strings осталось 346; новые section controls переведены.
- Настоящий GUI: импорт неизменного stepped-shaft, ввод Z=50 и масштаба 1:2,
  нажатие **Создать точный разрез**. Worker вернул настоящую кольцевую крышку
  R15/R3 с двумя exact arc loops, без polygon vertices. Raw quality остаётся
  `analytic_complete:false`: 2 uncertain pieces покрыты по известному upstream
  contract; `accept_incomplete` оставался false, uncovered pieces не скрывались.
- На листе видна штриховка и незаполненное отверстие. MOVE +15 мм и Undo прошли;
  SCALE отказал с полной отменой. EXPLODE дал редактируемые native curves/HATCH;
  AREA на настоящей бумажной крышке: **169.64600329384896 мм²**, эталон `54*pi`.
  Pattern delta 6 мм × scale 0,5 = **3 мм** бумаги.
- DXF **84622 bytes** повторно открыт GUI и CLI; полный section provenance
  совпал с исходным. Реальные Z=101 и касание Z=0 дали `empty` и `no_intersection`
  без новых entities/dirty state; SHA исходника не изменился. GUI завершился 0.
  [Runtime evidence и пределы](tests/benchmarks/native-model-sections-20261122.json).
- Это frozen one-plane geometry, не ступенчатые/ломаные/местные разрезы,
  не uncut assembly exceptions и не ассоциативная перестройка B-Rep.
  Cutting-plane arrows/captions остаются отдельными drafting controls.
- Remote CI `44954122076` на `da4eb88271`: Ubuntu и Windows gates прошли;
  macOS дошёл до другого старого теста `read_file_unicode` и упал при создании
  raw non-UTF-8 fixture (`os error 92`), до вызова проверяемой функции.
  Удалено ненужное создание файла: `read_file` обязан отказать ещё до filesystem IO.
  Сценарий отказа и успешный Unicode-файл сохранены; узкий Linux test и fmt прошли.
  Новый macOS run ещё не подтверждён.
- Полный локальный `cargo xtask ci` на section arc: **9/9 gates прошли**,
  включая extensions feature-off и WASM. Последняя правка filename fixture
  отдельно проверена существующим regression после правки.
- Дополнительная runtime-приёмка: в одном сохранённом DXF **125028 bytes**
  созданы три native вида при масштабах **1:2, 1:1, 1:4**; реальные INSERT scales
  **0,5 / 1 / 0,25**. GUI открыл тот же лист, screenshot трёх размеров прочитан.
  На настоящем EXPLODE-generated HATCH выполнен HATCHEDIT 45° → 30°:
  обе exact loops сохранены; Undo восстановил полный объект. GUI завершился 0.
- Приняты отдельные пункты «Поддержать разные масштабы видов» и
  «Сохранить редактируемость сформированной 2D-геометрии»: **59/172** приняты,
  **113** остаются открытыми. Это не закрывает неопределённости ordinary HLR,
  полную ассоциативность или остальные виды разрезов.

## Проекционные связи — приёмка 22.11.2026

- Добавлена `gost.model.projected_view`: first-angle top/bottom/left/right,
  наследование basis/масштаба/листа, бумажный промежуток и явный placement audit.
  Native curves не пересчитываются по display mesh. Ссылки образуют bounded DAG;
  исходные section views не принимаются за неразрезанную модель.
- MOVE родителя переносит потомки; потомок движется только по свободной оси.
  Несогласованные transforms отклоняются атомарно. Удаление родителя сохраняет
  геометрию и явный missing_parent; Undo возвращает активные связи.
  Clipboard переносит только реально скопированные связи без placeholder rebinding.
- Узкие engine/model проверки: **59/59 прошли**, all-target engine/UI Clippy,
  fmt, i18n и desktop/CLI debug build прошли до runtime-приёмки.
- Настоящий GUI импортировал неизменный native cylinder R5/H20 и создал Top
  реальным нажатием кнопки. Front [80,160], Top [80,135], Right [50,160]:
  вид сверху расположен снизу, справа — слева; промежуток 20 мм.
  Screenshot листа прочитан. Raw uncertain/covered quality не переписывается.
- На настоящем Drawing: MOVE родителя +[10,15] переместил все три INSERT;
  Undo восстановил полную геометрию. Top MOVE [0,-5] разрешён, [3,0] и SCALE 2
  отклонены с неизменными entities/undo/dirty. ERASE дал двум детям missing_parent
  без потери геометрии; Undo восстановил родителей.
- COPYCLIP/PASTECLIP одного ребёнка создал отдельную frozen копию: parent:null,
  original_parent:184, status:missing_parent, хотя исходный родитель остался
  в том же документе. DXF **116028 bytes** повторно открыт GUI и реальным CLI:
  полный model list, provenance, revision и orphan audit совпали. SHA исходника
  не изменился; GUI завершился 0.
  [Сценарий и пределы](tests/benchmarks/native-model-projections-20261122.json).
- Runtime обнаружил английский completion status при русском UI: model tick
  выполнялся до locale scope. Completion перенесён в scope фактически показанного
  языка; CJK сохраняет существующий fallback при отсутствии шрифта.
  Исправленный desktop повторно открыл DXF; реальное создание ребёнка показало
  **«Проекционно-связанный вид создан.»** (screenshot прочитан).
  Настоящие Undo/Redo создания восстановили полный model list; GUI завершился 0.
- Remote CI `44958624765` на `8f865d4de8`: **macOS и Ubuntu прошли**.
  Windows выявил bitwise сравнение hatch delta 6.000000000000001 с 6.0
  после поворота/обратного поворота DXF. Проверка теперь допускает <1e-12 мм
  только для transformed delta; прочие поля и точные границы сравниваются целиком.
  Это исправление тестового численного контракта, не изменение геометрии.
- Полный локальный `cargo xtask ci`: **9/9 gates прошли**, включая новый
  completion locale regression, feature-off и WASM. Обновлённый hatch roundtrip
  отдельно прошёл узкую проверку; debug desktop после locale fix собран и запущен.
- Принят пункт «Поддержать проекционные связи между видами»: **60/172** приняты,
  **112** остаются открытыми. Это не означает автоматическую перестройку B-Rep
  после изменения источника или полное соответствие всем требованиям ГОСТ.
- Полная source-change перестройка и stepped-shaft HLR остаются открытыми;
  cylinder placement smoke не подменяет канонический инженерный benchmark.

## Геометрические сечения — продолжение 22.11.2026

- `gost.model.section` получил `presentation:cutaway|detached|imposed`.
  Cutaway сохраняет прежнее поведение. Два новых режима создают только точные
  cap boundaries и HATCH, не показывая геометрию за плоскостью. Полный исходный
  projection payload всё равно валидируется; raw quality/provenance сохраняются,
  переключатель не обходит отказ при неполной геометрии.
- По ГОСТ 2.305-2008 §7.2: вынесенный контур — `GOST-OUTLINE`, наложенный —
  `GOST-THIN`, без обрезки или фоновой заливки исходного вида. Несколько cap-областей
  одного тела консервативно отклоняются для проверки §§7.9–7.10; это не
  автоматическая классификация всех multi-cap случаев как несвязных.
  Привязки размеров дополнительно ограничены плоскостью и рассечёнными телами.
- Engine model subset: **61/61 tests прошли**, включая оба новых consumer
  regressions — native curve types/holes/layers, отсутствие retained curves,
  исходный вид без изменений, Undo/Redo, полный DXF audit и atomic refusals
  для malformed provenance, raw unsupported quality и disconnected regions.
  Engine/UI all-target Clippy, fmt, i18n и desktop/CLI debug build прошли.
- Реальный GUI на неизменном canonical stepped-shaft SHA `94344e28…7039`
  создал оба режима реальными кнопками при Z=50 и масштабе 1:2.
  Наложенное сечение совмещено с настоящим cutaway; все прежние native entities
  остались неизменными. Оба русских completion status и лист прочитаны.
- EXPLODE каждого режима дал ровно **CIRCLE + CIRCLE + HATCH**:
  основной/тонкий контур, радиусы **7.500000000000003 / 1.4999999999999996 мм**,
  две exact arc loops без polygon vertices, незаполненное отверстие,
  pattern delta 6 мм × scale 0,5 = **3 мм** бумаги. Undo восстановил весь Store.
  DXF **107525 bytes** открыт GUI и CLI; полные model lists/provenance совпали,
  SHA исходника не изменился, GUI завершился 0.
  [Доказательства](tests/benchmarks/native-model-sections-20261122.json).
- Финальный полный `cargo xtask ci`: **9/9 gates прошли**, desktop/CLI собраны.
  После уточнения multi-cap диагностики тест использует действительно разнесённую
  вторую область, а не дубликат; узкий regression и fmt прошли.
  Пересобранный GUI показал кнопку **«Создать точное сечение»**; реальная новая
  геометрия содержит предупреждение §§7.3–7.9. DXF **117425 bytes** повторно
  открыт GUI и CLI с полным равенством данных и предупреждения; GUI завершился 0.
- Это пока не закрывает пункт вынесенных/наложенных сечений: автоматические
  секущие обозначения/оси, условность осевых отверстий §7.9 и source rebuild
  §7.11 ещё не приняты. Предупреждение сохраняется в новых видах.
  Приёмка roadmap остаётся **60/172**, открыто **112**.

## Автоматические центровые оси сечений — 22.11.2026

- Круговые внешние cap boundaries теперь получают центровые оси по умолчанию,
  без дополнительной команды или флага. Тот же native-stroke builder обслуживает
  обычную `gost.center`; подсчёт числа элементов не создаёт временную геометрию.
  Совпадающие точные центры объединяются с выбором большего радиуса; аппроксимации
  окружности из SPLINE/эллипса нет. Оси cap остаются frozen вместе с видом.
- Проверены текст и изображения таблицы 1 ГОСТ 2.303-68, §§7–11:
  длинный штрих **5–30 мм**, полный промежуток **с точкой 3–5 мм**, а не такой
  промежуток с каждой стороны точки. Исправлен прежний алгоритм, который для
  окружности D20 мог превращать центровые линии в сплошные.
  Рисунок симметричен; пересечение и окончания приходятся на штрихи.
- Для размеров <12 мм — сплошная тонкая. По умолчанию выход 3 мм, около порога
  D12–15 — до 4,5 мм для размещения полного рисунка. Явно заданный невозможный
  выход отклоняется атомарно; automatic policy переживает DXF и смену радиуса.
- Узкие проверки: **71 GOST / 62 model cases прошли**, engine all-target
  Clippy и debug desktop/CLI build прошли. Новые consumer regressions проверяют
  реальные dash/gap размеры, переход через 12 мм после DXF reopen, исходные exact
  cap loops без изменений и модельные оси разных бумажных масштабов.
- Настоящий GUI создал две секции canonical shaft без axis options:
  D15 мм на бумаге — **12 native GOST-CENTER lines**,
  D7,5 — **4 native GOST-THIN lines**. У большого вида положительная полуось:
  [0;2,5], [3,75;4,25], [5,5;10,5] мм; центральный/конечный штрих **5 мм**,
  полный dot interval **3 мм**, выход **3 мм**. Общий и увеличенный screenshots
  прочитаны; короткие dot strokes видны, данные проверены через настоящий EXPLODE.
- Реальная `gost.center` на D12 дала выход **4,5 мм**; explicit 3 мм отказал
  с неизменными entities/undo/dirty. DXF **94332 bytes** повторно открыт GUI/CLI:
  весь model state совпал; изменение D12→D11 после reopen дало сплошные тонкие
  оси с выходом 3 мм. Undo прошёл, GUI завершился 0.
- Полный локальный `cargo xtask ci` на автоматических осях: **9/9 gates прошли**,
  включая WASM и отключённое расширение. Новых runtime-install зависимостей нет.
- Remote GitHub Actions для pushed `2e9b6e1025`: Linux и macOS завершились
  успешно ([run 45024874350](https://github.com/mikiway902/russian-cadcraft/actions/runs/45024874350));
  Windows на последнем просмотре ещё выполнялся. Для предыдущего `b8d7ac25ec`
  Windows и macOS наблюдались `success` (run 45019728611); это не приёмка установщиков.
- Общая нотация/симметрия некруговых сечений, §7.9 и source rebuild ещё открыты.
  Приёмка roadmap остаётся **60/172**, открыто **112**.

## Автоматические обозначения видов и сечений — 22.11.2026

- Проверены текст и изображение §5.9 ГОСТ Р 2.316-2023, издание февраля 2025
  с поправкой ИУС 9-2024: общий алфавит независимо от количества листов,
  исключённые буквы и переход к цифровым нижним индексам.
  Отдельно изучены публичные справки АСКОН v24 об автосортировке и её настройках.
- `gost.section`, `gost.view` и создание `gost.section.view` без `label`
  выбирают первое свободное обозначение по native TEXT/MTEXT модели, всех листов
  и определений блоков. После А…Я / A…Z с нормативными исключениями —
  А₁, Б₁, … / A₁, B₁, …, затем индекс 2 и далее.
  Индексированные надписи — обычный редактируемый MTEXT, без взрыва в линии.
- Сканирование ограничено 100000 сущностями и 8 МиБ текста; отказ не создаёт
  частичных штрихов и не заменяет результат повторной «А». Для обычных букв —
  битовая маска без выделения памяти на подпись; для встреченных индексов —
  отдельные битовые маски. На каждом UI frame документ не сканируется.
- Узкие проверки: **74 GOST / 11 legacy drawing / 11 GOST UI cases прошли**;
  font regression проверяет реальную геометрию нижнего индекса и plain text.
  Новый consumer regression покрывает оба алфавита до индекса 2, DXF, Undo,
  форматированный MTEXT, другой лист и атомарный отказ по лимиту текста.
- Настоящий GUI 18067 создал А через меню секущей плоскости и Enter, затем Б
  через меню обозначения вида и Enter. Форматированный «В — В (1:2)» и Г
  зарезервировали буквы: следующая надпись — Д; Undo снова освободил Д.
  После 24 букв автоматически получено «А₁—А₁».
- Пустое поле в настоящем GUI редактора многогранного разреза дало «Б₁—Б₁»;
  native source box **40×20×30 мм**, сечение Z15, бумажный масштаб 1:2.
  Prompt/editor/created screenshots прочитаны: русский текст, уменьшенные
  нижние индексы и реальные штрихованные контуры видны.
- На rebuilt GUI 18068 новый разрез получил В₁; вычисленное обозначение
  вернулось в поле редактора. Следующее нажатие «Применить вид» со сменой
  Z15→Z20 сохранило В₁. Явное удаление обозначения пережило последующую смену
  плоскости; два изолированных Undo восстановили весь canonical view state.
- Итоговый DXF **80729 bytes** открыт настоящими GUI и CLI: полный набор native
  paper entities и metadata обоих многогранных видов совпал. Следующее свободное
  обозначение в обоих процессах — **Г₁**; GUI Undo восстановил исходные entities.
  Первый DXF roundtrip нормализовал `TEXT.insert` для aligned TEXT, не меняя
  `alignPt` и остальных полей; MTEXT сохранился полностью. После нормализации
  повторный roundtrip дал полное равенство. Оба GUI завершились 0.
- Полный `cargo xtask ci` на этой реализации: **все 9 gates прошли** за 488,61 с,
  включая workspace tests/Clippy, i18n, WASM, disabled-extension и реальный worker.
  Существующие четыре WASM dead-code warnings не скрывались.
- Общая группа связанных обозначений, автоматическая перенумерация и приоритет
  типов КОМПАС ещё не реализованы; самостоятельные пользовательские надписи
  не переписываются. Это не закрывает всю нотацию точных B-Rep-сечений,
  §7.9/§7.11 или задачу вынесенных/наложенных сечений.
  Приёмка roadmap остаётся **60/172**, открыто **112**.

## Фактический масштаб в обозначениях — 22.11.2026

- При создании/перестроении обозначенного многогранного вида/разреза после
  обозначения автоматически печатается фактическое отношение: «А—А (1:2)»,
  «Б (2,5:1)». Основание — §5.11 ГОСТ Р 2.316-2023; прочитан текст издания
  февраля 2025 с поправкой ИУС 9-2024. Величина берётся из геометрического
  `View.scale`, не из model DIMSCALE и не из текстового title-block SCALE.
  Явно печатается и 1:1: изменение реквизита не скрывает отличный масштаб.
- Узкие **11 legacy drawing / 74 GOST cases**, engine Clippy и debug build прошли.
  Контрактный тест проверяет 4:1, 2,5:1, 1:1, 1:2, 1:10, размерные измерения
  и бумажную высоту; fixture использует основной масштаб 1:5 и DIMSCALE 8.
- Настоящий GUI 18069, native box 40×20×30 мм: через редактор создан разрез
  «А₁₂—А₁₂ (1:2)», затем тем же редактором `scale` изменён 2→0,4:
  надпись стала «А₁₂—А₁₂ (2,5:1)», native paper rectangle — 100×50 мм.
  Оба screenshots прочитаны; индекс уменьшен и расположен ниже, масштаб
  печатается обычной строкой с десятичной запятой.
- Смена title-block SCALE на 1:5 не изменила фактический масштаб вида/надпись.
  Изменение исходника до 48×20×30 мм перестроило контур до **120×50 мм бумаги**,
  сохранив 2,5:1. EXPLODE показал native MTEXT высотой **7 мм**;
  Undo восстановил все paper entities. Финальный screenshot прочитан.
- DXF **70140 bytes** открыт GUI и настоящим CLI: reopened paper entity lists
  и canonical metadata вида совпали; native lowered MTEXT caption сохранился.
  Regenerated title attributes при первом DXF read нормализовали native `props`
  и baseline `insert` при неизменных `alignPt`; полное исходное entity equality
  до этой нормализации не заявляется. GUI завершился 0.
- Полный локальный `cargo xtask ci`: **9/9 gates прошли** за 426,40 с,
  включая workspace tests/Clippy, i18n, WASM, disabled extension и model worker.
- Это пока caption многогранного механизма, не общие подписи B-Rep и не
  автоматическая связь секущей плоскости с исходным видом. Задача полных
  вынесенных/наложенных сечений остаётся открытой; приёмка **60/172**.

## Стрелки сечений без букв — 22.11.2026

- Для несимметричных наложенных сечений и сечений в разрыве (§7.5
  ГОСТ 2.305-2008) `gost.section` поддерживает `label:null`.
  Интерактивный путь — `NoLetters` вместо обозначения; Enter сохраняет
  прежний автоматический выбор свободной буквы.
- Разомкнутые концы и стрелки вынесены в один paper-space builder с optional
  lettering и прямым callback emitter. Обычные `gost.section`/`gost.view` используют
  его стрелки без промежуточных arrow vectors и временных handle strings.
  Без букв не сканируется алфавит и не читается высота текста;
  guard неиспользуемого слоя `GOST-TEXT` не блокирует построение.
- Узкие **75 GOST / 11 legacy drawing cases**, engine/UI Clippy, i18n и debug build
  прошли. Новый consumer case проверяет реальные штрихи/стрелки, заблокированный
  текстовый слой, свободную А после построения и атомарный отказ на `caption`.
- Настоящий GUI 18070: меню секущей плоскости → точки (40;180)/(140;180) →
  `nOlEtTeRs`. Получены native **4 LINE + 2 SOLID**, без TEXT/MTEXT.
  Концевые штрихи **10 мм**, точки стрелок (42,5;180)/(137,5;180),
  головки **5 мм**, включённый угол **15°**. Prompt, лист и увеличенные
  стрелки прочитаны на screenshots; русский prompt объясняет `NoLetters`.
- Ошибочный `label:null + caption` сохранил entities/undo/dirty.
  Следующая обычная надпись получила А, Undo вернул исходные entities.
  JSON `reverse:true` создал обратные стрелки при заблокированном `GOST-TEXT`.
- DXF **66216 bytes** открыт GUI и настоящим CLI: полные native paper entity lists
  совпали без нормализующих исключений. GUI завершился 0.
- Полный `cargo xtask ci`: **9/9 gates прошли** за 412,90 с, включая
  workspace tests/Clippy, i18n, WASM, disabled extension и реальный model worker.
- Это ручная нотация, не генератор сечения или автоматическая классификация
  симметрии; для симметричного сечения §7.3 не требует таких стрелок.
  Общая parent-view связь, §7.9 и source rebuild остаются открытыми;
  весь пункт вынесенных/наложенных сечений не принят: **60/172**, открыто **112**.

## Source-bound обозначения точных сечений — 22.11.2026

- `gost.model.section` принимает `source_view` и optional `label`. Исходный
  ordinary view должен соответствовать модели/revision/fingerprint, находиться
  на том же mm-листе и показывать плоскость с ребра; INSERT положительный,
  равномерный, без поворота/зеркала/обёртки. Без `source_view` прежний
  geometry-only контракт сохранён; `label` без исходного вида отклоняется.
- Общий `CuttingPlane` строит штрихи/стрелки в paper mm с переводом в native
  source block с учётом base/масштаба. Буквы — свободные либо явно заданные,
  включая нижние индексы; target caption использует общий actual-ratio formatter.
  Для несимметричного наложенного режима — стрелки без букв/caption.
- `section.notation` v1 хранит активный source, original audit и исходный масштаб.
  MOVE источника переносит его marks, MOVE результата — его caption, без
  дополнительного наследования перемещения между ними. Scale/rotate/mirror,
  смена листа, дублирующий INSERT и вложенная обёртка активного источника
  отклоняются атомарно. Event callbacks не вызывают worker/source I/O.
- Удаление результата очищает только его marks. Delete/EXPLODE источника даёт
  `missing_source`; сечение/caption сохраняются. Exploded native primitives
  теряют association tags, не видимую геометрию. Без восстановления по совпавшему
  handle, ближайшему виду или `original_source_view`.
- Clipboard remap использует только реально переданные native views:
  whole pair → copied source, section-only → missing, source-only → удаление
  только скопированных orphan marks. Snapshot placeholders не активируют связь.
  Восемь consumer regressions охватывают COPY, clipboard/system DXF,
  cross-document collisions, повторное копирование, Undo/Redo.
- Дополнительные девять consumer cases проверяют бумажные размеры при source
  scales (model mm/paper mm) **0,25/2/10** и ненулевом base, indexed caption, MOVE, delete/EXPLODE,
  locked unused text layer, DXF, face-on refusal, alias/wrapper rollback.
  Native model group — **79 cases**; engine/UI Clippy и i18n прошли.
  Финальный `cargo xtask ci` после уточнения UI: **9/9 gates**, **308,84 с**;
  workspace tests/Clippy, i18n, WASM, disabled extension и real worker прошли.
- Реальный GUI 18071: IGES box **10×20×30 мм**, Front **2:1**,
  Z=15/+Z, detached **1:2**, source `184`, section `189`, label А12:
  настоящие source selector, поля и кнопка создания. Получены native
  **4 LINE + 2 SOLID + 2 MTEXT** marks; штрихи 10 мм, наконечники 5 мм/15°,
  tips (47,5;160)/(92,5;160), высота букв/caption 7 мм. Caption
  **А₁₂—А₁₂ (1:2)**, target rectangle **5×10 мм**, HATCH 3 paper mm.
- GUI imposed branch сохранил `label:null` даже после А12 в скрытом поле:
  source-scaled Z=20 section — **4 GOST-THIN LINE + HATCH**, без текста.
  Это проверка механизма несимметричного режима, не доказательство симметрии
  данного прямоугольника или полной нормативной корректности наложения.
- Реальные MOVE, scale refusal, source/target EXPLODE, pair COPY и Undo
  сохранили ожидаемые native entities/metadata; ошибочный scale не изменил
  entities/undo/dirty. Проекционный top-потомок создан при уже существующих
  marks; MOVE семьи перенёс его, но не отдельное сечение.
- DXF **108818 bytes**: GUI reopen сохранил полные paper entity lists и metadata
  четырёх views, обе source associations и MOVE/Undo. Final GUI 18072 подтвердил
  повторное открытие и уточнённый русский текст «несимметричные».
  Обе GUI-сессии завершились **0**. Screenshots формы, листа, MOVE,
  наложения, final guidance и reopened sheet прочитаны.
  Standalone CLI завершился 0: полные reopened paper entities и metadata
  совпали с GUI; source EXPLODE дал **12 LINE + 4 SOLID + 2 MTEXT** для
  двух групп, обе связи стали missing; Undo восстановил entities/metadata.
  Фактический HATCH: native delta 6 × scale 0,5 = **3 мм**.
- Никакой автоматической классификации симметрии, §7.9 или B-Rep rebuild
  по §7.11 этим не принято. Canonical shaft Front остаётся **20 uncertain /
  4 uncovered**; его качество не подавлялось. Весь пункт вынесенных/наложенных
  сечений остаётся открытым: **60/172**, открыто **112**.

## Проекционные связи точных сечений по умолчанию — 22.11.2026

- Для новых source-bound `gost.model.section` включён `projection_link:true`:
  ориентация определяется исходным видом и направлением взгляда.
  Вынесенное сечение сохраняет выбранную координату вдоль следа плоскости,
  поперечная координата выравнивается по исходному виду. Наложенное получает
  масштаб источника и фиксированный центр на следе; неверный масштаб отклоняется.
  Явное `projection_link:false` сохраняет свободное размещение.
- MOVE источника переносит связанные сечения; общий selection не удваивает
  перенос. Вынесенное допускает независимый MOVE только вдоль следа,
  наложенное — нет. Недопустимые преобразования отклоняются атомарно.
  Обработчик работает после ordinary projection family и до source notation,
  без worker/source I/O.
- Notation v2 хранит handle-free constraint и immutable original audit.
  v1 мигрирует в v2 с `projection:null`, `projection_link:false`: старые сечения
  не перемещаются и не получают связь самовольно. COPY/clipboard remap,
  orphan/Undo и nonzero base покрыты consumer regressions.
- **90 model cases прошли**, включая 11 новых; engine/UI Clippy, i18n,
  desktop/CLI build прошли. Финальный `cargo xtask ci`: **9/9 gates**,
  **331,06 с**; существующие WASM warnings не подавлялись.
- Реальный GUI 18073: IGES box 10×20×30 мм, source `184` в [60;130],
  Front 2:1. Вынесенное `189`, Z=15/+Z, scale 1:2, requested [140;130]
  получило **[140;165]**, up [0;-1;0], автоматическую А и caption **А—А (1:2)**.
  Поля GUI обновились фактическим положением. Native bbox **5×10 мм**,
  caption 7 мм, HATCH 3 paper mm; EXPLODE/Undo восстановил entities/metadata.
- Реальный opt-out оставил свободное сечение неподвижным при MOVE источника.
  Оно удалено из итогового листа. Пустой результат Z=100 показал русский
  статус, не изменил введённые [123;111], entities/undo/dirty.
- Наложенное `1A7`, Z=20, сначала отказало на неверном масштабе без мутации.
  При 2:1 requested [200;200] получило **[60;190]**; обновились поля GUI.
  Native bbox [60;150]..[80;190], 4 GOST-THIN LINE + HATCH, без текста.
  Независимый MOVE отказал; source MOVE и common selection перенесли оба
  связанных сечения ровно один раз. Undo восстановил полный список entities.
- DXF **109158 bytes**: GUI reopen сохранил полные paper entity lists и
  metadata; оба constraint активны после открытия, MOVE/Undo проверен.
  Финальный screenshot прочитан; GUI завершился **0**. Standalone CLI
  завершился **0**, подтвердил равенство GUI/CLI entities/metadata,
  наследование MOVE обоими сечениями и точный Undo.
- Реальный прежний DXF **108818 bytes** проверен новым standalone CLI:
  обе v1 связи мигрировали в независимые v2 без сдвига сечений; ordinary
  top-потомок продолжил наследовать MOVE. Undo восстановил entities/metadata.
- Raw quality box не скрыто: analytic_complete=false, 8 uncertain,
  существующий covered-piece контракт, accept_incomplete=false.
  Симметрия §7.3, осевые отверстия/углубления §7.9 и B-Rep rebuild §7.11
  этим не приняты. Canonical shaft Front остаётся **20 uncertain / 4 uncovered**.
  Весь пункт сечений открыт: **60/172**, открыто **112**.

## Координаты наложенного сечения переменного профиля — 22.11.2026

- Исправлена обнаруженная при проверке формулы ошибка: наложение не должно
  совмещать вдоль следа центры bbox общего вида и локального сечения.
  Fold сохраняет модельную координату вдоль следа; центрирование применяется
  только поперёк. Удалено больше не нужное поле `SourceTrace.bounds`.
  Сохранённые frozen constraints не перепозиционируются самовольно.
- Новая consumer regression проверяет off-centre cap, actual source scales
  **0,25/2/10**, нулевой и ненулевой base, физические paper coordinates,
  DXF, common selection MOVE и Undo. **91 model case прошёл**.
  Первоначально исправлены test-only compile error (`EntityStore` не имеет
  `iter_mut`) и Clippy deny `unreachable!`; финальные engine/UI Clippy и
  desktop/CLI build прошли.
- Финальный `cargo xtask ci`: **9/9 gates**, **422,46 с**.
- Реальная fixture `tests/fixtures/models/off-centre-step.sc`:
  native SolidCraft/63, единый B-Rep из wide base 100×20×10 и neck
  [30;0;9]..[50;20;30]. SHA256
  `cffca7f172879e4bd64cfffde7df33e32e95dd5d019f01e9c8f7b3eb3391cb80`.
  Front source `184`, at [50;130], scale 1:1; raw 16 uncertain,
  analytic_complete=false, существующий covered-piece контракт.
- Настоящий GUI 18074: imposed, source selector, plane Z=20/+Z, requested
  [200;200], scale 1. Кнопка создала `18D` в **[50;160]** и обновила поля.
  EXPLODE измерил **[80;140]..[100;160]**, 4 GOST-THIN LINE + HATCH
  с шагом **3 мм**. Это соответствует world X=30..50, а не центру общего вида.
  Raw section quality: 8 uncertain, analytic_complete=false;
  accept_incomplete=false, без mesh fallback или подавления качества.
- EXPLODE/Undo, common source+target MOVE/Undo, GUI DXF reopen и настоящий
  CLI сохранили полные paper entity lists и metadata. Source MOVE после CLI
  reopen перенёс section в [55;167]; Undo точный. DXF **95109 bytes**.
  Прочитаны completed GUI fields и final native reopened sheet;
  GUI завершился **0**. Сценарий проверяет координаты, не принимает симметрию.
- Отдельный реальный probe сохранён как
  `tests/fixtures/models/off-centre-inclined-cylinder.sc`:
  radius 5, height 100, axis [0,6;0;0,8], plane Z=20.
  Front создан без accept-incomplete (raw 4 uncertain), но section worker
  отказал **RPC -32005**: cap face 2 / edge 0 — multi-span spline,
  exact hatch boundary unavailable, no fitting. Нового view нет.
  Отказ прочитан в GUI; повторного запуска для подтверждения не было.
  Это **открытое ограничение**, не успешное эллиптическое сечение.
- Симметрия §7.3, §7.9 и B-Rep rebuild §7.11 остаются открытыми;
  canonical shaft Front остаётся **20 uncertain / 4 uncovered**.
  Полный пункт сечений не принят: **60/172**, открыто **112**.

## Native multi-span spline-границы сечений — 22.11.2026

- Устранён предыдущий отказ наклонного цилиндра: public checked
  `NurbsCurve::pieces` выполняет homogeneous knot insertion. Polynomial
  degree ≤9 и positive-weight rational quadratic spans выдаются как Seg2;
  endpoint weights нормализуются projective reparameterization.
  Нет sampled geometry, ellipse recognition, fitting или polygonization.
  Controls/spans ограничены до decomposition; прежние cap/deadline/provenance
  guards сохранены. Иные rational degrees остаются явным отказом.
- **2 geometry unit cases** проверили площадь/кривизну semicircle с неединичными
  endpoint weights и polynomial span с реально вставленным узлом.
  **9 worker section cases прошли**. Прежний oblique test больше не принимает
  отказ как успех: проверяет настоящий curved cap, площадь и 3D locus.
  Новый native test проверяет обе kept sides и source geometry/reference
  snapshots. Worker Clippy и native worker build прошли.
- Финальный `cargo xtask ci`: **9/9 gates**, **953,11 с**; workspace,
  i18n/assets/layers, WASM, disabled extension и весь real worker прошли.
  Существующие четыре WASM dead-code warnings не подавлялись.
- GUI 18075, public `gost.model.section` через `engine.execute`: та же fixture
  `off-centre-inclined-cylinder.sc`, Front `184` [60;100], 2:1, plane Z=20/+Z,
  imposed `18D` в **[60;140]** без accept-incomplete. Raw section HLR:
  **analytic_complete=true**, uncertain/bounded/sampled/unsupported/import/open
  — **0**; source raw 4 uncertain не переписывался.
- EXPLODE: **5 native rational quadratic SPLINE + HATCH**, без LINE подмены.
  Paper ellipse center [90;140], radii 12,5/10 мм,
  bbox **[77,5;130]..[102,5;150]**, GOST-THIN, hatch 3 paper mm.
  Native numerical AREA **392,6990733607209 мм²**; reference 125π,
  проверенный допуск сравнения 1e-4 мм². Это numerical inquiry, не certificate.
  Reported native planar-read tolerance **8,343353085309888e-5 мм** сохранён.
- Source/common MOVE, EXPLODE/Undo и GUI DXF reopen сохранили полные paper
  entities/metadata. После DXF совпали также **полные geometry objects всех
  native SPLINE** и native HATCH AREA. DXF **95492 bytes**; обе screenshots
  native surface/reopened detail прочитаны, GUI завершился **0**.
- Настоящий CLI заново создал сечение через новый worker с analytic_complete=true
  и теми же полными paper entities, что GUI. Отдельный CLI reopen/MOVE/Undo
  сохранил entities/metadata; оба вызова exit **0**.
- Это не вся поддержка freeform, симметрия §7.3, §7.9 или B-Rep rebuild §7.11.
  Canonical shaft Front остаётся **20 uncertain / 4 uncovered**.
  Пункт сечений открыт: **60/172**, открыто **112**.

## Автоматическое оформление симметричных сечений — 22.11.2026

- Для новых linked detached/imposed того же фактического масштаба без явной
  буквы worker проверяет отражение **всей material Region2, включая отверстия**.
  Native planar difference, tolerance 1e-9..1e-6 мм; без выборочных точек,
  fitting, polygonization, bbox-only или area-only классификации.
  Отказы ядра не подавляются. Raw HLR quality остаётся прежним.
- Центр вычисляется по экстремумам **вдоль заданной оси и её нормали**:
  середина world bbox не обязана лежать на наклонной оси треугольника.
  Регрессия проверяет реальную extruded triangular prism с обеих kept sides.
  Conic/polynomial extrema вычисляются аналитически/по корням производных.
- Clean wire cutover `cadcraft-section/2`; строгий nullable report только
  для запрошенного анализа одной cap. Общий `SectionCap::conservative_bounds`
  даёт host validation без tessellation, включая неполярные conics.
- При подтверждении — native ось без стрелок, букв и caption по §7.3.
  Наложенный результат не дублирует ось в source block. Общий AxisPattern
  сохраняет штрихи/интервалы и исключение <12 мм по ГОСТ 2.303 §11.
  Явная буква, free placement, другой масштаб, разрез сохраняют прежний стиль.
  Verified target block защищён от геометрического изменения до EXPLODE.
- **97 model engine cases**, **5 GOST axes cases**, **15 IO section cases**
  прошли; root doc/IO/engine/UI all-target Clippy, i18n и desktop/CLI build
  прошли. **13 worker section cases** и **2 native extrema unit cases** прошли.
  Различная native сегментация эллипса не считается нарушением контракта;
  numerical area проверяется с 1e-4 мм², а не как symbolic integral.
  **3 real transport cases**, worker all-target Clippy и финальный native build
  прошли. После удаления запрещённого unreachable! из проверяемого match
  реальный CLI повторно создал curved cap: entities/report совпали целиком.
- Финальный CI 23.11.2026: **все 9 gates прошли**, **897,94 с**,
  `CARGO_BUILD_JOBS=1 cargo xtask ci`. Ни один gate не пропущен; весь native
  worker suite прошёл. Четыре прежних WASM dead-code warnings сохранены.
  Первый полный запуск прерван внешним deadline 3600 с при native linking;
  следующий отменён после диагностики пяти параллельных linker процессов
  в LLVM StringTableBuilder. Для успешного полного запуска ограничена только
  параллельность сборки, не состав проверок; постоянный config не менялся.
- Реальный GUI 18076, **кнопка** «Создать точное сечение»: step fixture,
  source `184` [50;130], 1:1, imposed `18D`, Z=20/+Z.
  Requested [200;200] → actual **[50;160]**, поля GUI обновлены.
  Report axis [1;0], center [40;−10], symmetric=true, tolerance **1e-9 мм**;
  notation v3 symmetry_axis, source_marks **0**. EXPLODE:
  **4 GOST-THIN LINE + HATCH + 6 GOST-CENTER LINE**, без текста/стрелок.
  Raw **8 covered uncertain** не заменены на analytic-complete.
- Actual GUI public command: detached без параметра scale сохраняет canonical
  scale=1 и symmetry_axis. Явная А возвращает 8 source marks и обычную надпись.
  Source/common MOVE переносит результат один раз; Undo/EXPLODE восстанавливают
  полные paper entities. Step DXF **94345 bytes**, GUI/CLI reopen:
  все paper entities и полные model metadata совпали; CLI MOVE/Undo точен.
- Inclined-cylinder fixture: GUI public command, 2:1, Z=20/+Z, imposed `18D`
  в **[60;140]**. Report center [15;≈0], tolerance **1e-9 мм**, symmetric=true.
  Raw analytic_complete=true, все uncertain/bounded/sampled/unsupported/import/open=0.
  **5 native SPLINE + HATCH + 6 GOST-CENTER LINE**, без стрелок/букв.
  Все пять полных SPLINE geometry objects совпали с предыдущим proof;
  native AREA осталась **392,6990733607209 мм²**.
- Inclined DXF **94948 bytes**: GUI/CLI reopen сохраняют полные native entities
  и model metadata. Реальный CLI заново создал сечение через worker:
  paper entities совпали целиком; metadata различались **только phase_ms**.
  Source/common MOVE и Undo после reopen точны. GUI завершился **0**.
- Actual legacy DXF v1 (`source-bound-section.dxf`) остаётся independent;
  actual v2 (`off-centre-step-imposed.dxf`) сохраняет constraint и cutting-plane.
  GUI/CLI native entities совпали, MOVE/Undo сохранил старый контракт.
  Миграция в v3 не переклассифицирует существующие обозначения.
- Прочитаны screenshots manager guidance/completed fields, native step sheet,
  detached/explicit comparison и inclined native sheet в
  `target/coexistence/proof/symmetry-*.png`.
- Следующая §7.9 fixture создана в `target/model-worker-smoke/axial-cross-bore.sc`:
  shaft cylinder X, R15×80; transverse bore Y, R4, X=40.
  Реальный CLI загрузил обе features, но detached plane X=40 отказал:
  `multiple cross-section cap regions need component/convention review`.
  Это зафиксированный **открытый отказ**, не успех; повторно для подтверждения
  не запускался. Нормативный рисунок 40 (PDF page17) прочитан визуально.
- Это не полная приёмка сечений: §7.9 и B-Rep rebuild §7.11 открыты.
  Canonical shaft Front остаётся **20 uncertain / 4 uncovered**.
  Принято **60/172**, открыто **112**.

Ни один из этих результатов не закрывает полный новый roadmap. Точные B-Rep-проекции, сборки, нормативные профили, полная русификация, кроссплатформенные установки и выпуск остаются в активном плане.

## Полные native-контуры осевых полостей — 23.11.2026, в работе

- Wire cutover `cadcraft-section/3`: отдельные native `outlines`,
  диапазоны `outline_omissions`, nullable `axis_span_mm`. Старые сохранённые
  notation v1/v2/v3 не переклассифицируются.
- Detached/imposed выводят восстановление из presentation; подменой canonical
  flag отключить §7.9 нельзя. Material HATCH не заполняет отверстие.
- Engine: 99 model cases прошли; новый physical-span regression после исправления
  несовместимого тестового up также прошёл. Strict IO: **26 cases прошли**.
  Desktop/CLI native build прошёл. Это не полный CI новой реализации.
- Actual GUI **18077**, **кнопка «Создать точное сечение»**:
  `axial-box-bore.sc`, source **184**, imposed **18B**, plane X=0/+X.
  Scale 1:1, requested [50;100] → actual **[70;150]**, поля GUI обновлены.
  Две cap-области соединяются двумя открытыми native LINE-контурами;
  material AREA **330+330=660 мм²**, отверстие 8×30 остаётся пустым.
  EXPLODE: **2 HATCH + 6 GOST-THIN LINE + 6 GOST-CENTER LINE**,
  без текста/стрелок. Symmetry [0;−1], center [0;0], true, tol **1e-9 мм**;
  native span [−15;15], не control hull/bbox.
- Source/common MOVE и Undo, EXPLODE/Redo/Undo: полные entities и metadata
  восстановлены. Source+section COPY после reopen перенёс связь на скопированный
  source; Undo вернул полные entities/metadata.
- DXF **96574 bytes** `target/coexistence/proof/axial-box-imposed.dxf`:
  actual GUI/CLI reopen — все paper entities и model metadata совпали.
  Оба native view INSERT совпали с исходными. У frame attributes reader
  нормализовал дополнительные props; это не утверждение byte-equality всего файла.
- Прочитаны actual screenshots manager guidance, completed fields и native sheet
  `target/coexistence/proof/axial-box-*.png`; полный контур и пустое отверстие видимы.
- Worker initial acceptance: **9 unit cases прошли, 16/20 sections прошли**.
  Четыре отказа исправляются; transport ещё не запускался после этих отказов.
  Cap/outline budget 10k ошибочно применялся ко всему HLR; aggregate output
  исправлен на decoder contract **100k segments /1m controls**, без изменения
  прежнего native track/ray/deadline и без truncation.
- Строгая symmetry выявила реальную точность native half-space:
  cross-bore source cap имеет gaps до **1,7696746e-6 мм**;
  inclined Conic — до **1,04190398e-6 мм**.
  Плавающая диагностическая оценка расстояния отражённого endpoint до всей
  native границы: cross-bore **1,916171382e-7 мм**,
  inclined **3,375426654e-7 мм**, open-curved **3,512702020e-7 мм**.
  Аналитические Line/Arc distances и roots стационарного Conic polynomial —
  диагностический расчёт, **не формальный interval certificate**.
  Это больше report tol1e-9: симметрия идеальной модели не даёт права
  объявлять actual displayed curves строго симметричными. Snapping, расширение
  tolerance и подгонка не применяются; full roadmap acceptance остаётся открытой.
- Следующий worker check: **12 unit cases и 19/20 sections прошли**.
  Cross-bore straight/inclined и open-curved восстановлены без ложной strict
  symmetry; прежние symmetric native fixtures остались true.
  Единственный оставшийся отказ — stepped coplanar case.
- Direct native probe обнаружил дополнительную особенность ancestry:
  исходное ребро при Y=0 имеет interval **[0,5;1]** (X=20…40),
  half-space расширяет его до **[0,325;1]** (X=13…40), но история оставляет
  только `Edge operand0`, без `Meet`. После вычитания coplanar face остаётся
  X=13…20. Прежний blanket original-edge guard терял этот свежий участок.
  Исправление требует равенства authoritative curve+NURBS parameterization,
  расширенного native interval, actual incident cap/exterior ancestry и полного
  certificate принадлежности отображаемого subspan свежему restored chain.
  Исходный interval и empty-origin новый край X=20 не подавляются.
  Но instrumented regression всё ещё отказал: **две caps и ни одного restored
  source face**. Следовательно, расширенное Edge ancestry — не единственная
  причина: исследуется выделение fresh границы restored sheet. §7.10 не ослаблен.
- Raw probe: `target/coexistence/proof/axial-step-ancestry-probe.txt`.
  Все шесть raw precision responses сохранены в
  `target/coexistence/proof/axial-native-symmetry-evidence.json`.
  Parent независимо пересчитал complete-boundary Line/Arc distances для обоих
  знаков cross-bore и open-curved; все четыре значения совпали с диагностикой.
  Probe Rust source и manifest удалены; dependency checkout не менялся.
- Host cap-only quality regression прошёл; integrity tests выявили старую
  противоречивую fixture `analytic_complete:true` при `open_bodies:1`.
  Fixture приведена к реальному incomplete report, её explicit-accept тест
  прошёл. Sampled retained HLR не рисуется в detached/imposed, но raw quality
  остаётся false; ordinary/cutaway по-прежнему требуют complete displayed HLR.
- Итоговый CI пока **не прошёл**: последнее полное выполнение остановилось
  на указанном quality contract; последующие gates не считаются пройденными.
- Actual CLI без `accept_incomplete` создал geometry-only detached cross-bore
  X=40/+X после разделения cap и undrawn HLR quality. Raw report остался
  **sampled=2, uncertain=1, analytic_complete=false**, с явным предупреждением.
  DXF **82708 bytes**, `axial-cross-bore-cap-only.dxf`.
- Actual GUI **18078** открыл этот DXF: прочитан screenshot
  `axial-cross-bore-native-sheet.png` — полная окружность и две области
  материала, отверстие не заштриховано. EXPLODE: **2 HATCH + 1 CIRCLE +
  14 LINE** (контур/центровые оси), без ARC/SPLINE/Text и без двойных дуг.
  Native AREA: **234,86699024783658 + 234,866988023337 мм²**.
  EXPLODE/Undo сохранил полные entities и metadata; GUI закрыт штатно.
- Actual native timeline и clipped-sheet probe уточнили stepped root cause:
  half-space открытого restored листа расширяет source edge [0;0,5]→[0;1]
  либо меняет его параметризацию на обратную, сохраняя `Edge operand0`.
  Поэтому правило «любой Edge0 — старый край» удаляло всю свежую границу.
  Реализуется exact native interval subtraction сохранённого края и сборка
  цепей по реальной топологии, без endpoint snapping. Проверка ещё впереди.
- Inclined cross-bore: actual CLI, plane [1;0;0,2], negative,
  geometry-only detached, без `accept_incomplete`. DXF **85712 bytes**.
  Actual GUI18078: native **5 SPLINE + 2 LINE + 2 HATCH**,
  AREA **241,81036153013503 + 241,81035931437322 мм²**.
  Полный внешний контур и пустота видимы на прочитанном
  `axial-inclined-native-complete.png`; первый screenshot был неполно
  кадрирован и не использован как доказательство полного контура.
  EXPLODE/Undo восстановил полные entities/metadata; GUI завершился **0**.

## Смена приоритета по запросу пользователя — 23.11.2026

- Этап 5 и зависимая 3D/B-Rep-ассоциативность отложены, не закрыты.
  Дальнейшие доработки импорта и автоматического превращения моделей
  в чертежи приостановлены; существующий работающий импорт сохраняется.
- Активная задача переключена на аудит самостоятельных 2D-возможностей
  по ГОСТ: листы/основные надписи, линии/оси, размеры/допуски,
  инженерные знаки, ручное оформление сечений, спецификации,
  нормоконтроль, интерфейс, сохранение и печать.
- В `ROADMAP.md` зафиксирован новый порядок. Счётчик 60/172 не увеличен:
  перенос в отложенные не является выполнением. Незавершённые 3D-изменения
  и ранее зафиксированные отказы не объявлены прошедшими приёмку.

## Дополнительные форматы самостоятельных 2D-листов — 23.11.2026, проверено

- Таблицы 1–2 ГОСТ 2.301-68 переиспользуются из существующего каталога
  нормативных данных; build script генерирует статический массив без второй
  runtime-таблицы. Добавлены все 19 дополнительных форматов таблицы 2.
- Общий каталог используется в создании листов, смене формата и проверке
  рамок книги; оба диалога получают его через `gost.sheet.formats`.
- **78 GOST engine tests прошли**: дополнительные A1x3/A4x4 проверены
  по точным табличным размерам в обеих ориентациях, с рамками, реквизитами,
  сохранением пользовательской геометрии, DXF и Undo/Redo.
- Первоначальная новая проверка ошибочно искала `SHEETS` в форме 2а,
  где этой графы нет; исправлена проверка, не структура основной надписи.
- После разделения нового regression-сценария **Clippy engine/UI all-targets
  с `-D warnings` прошёл**, targeted book regression и desktop/CLI build прошли.
- Реальный CLI без доступного 3D worker создал все 19 дополнительных форматов
  в обеих ориентациях. Измерены **38 PDF**: физические размеры совпали с таблицей 2
  в пределах 0,01 мм. Повторное открытие DXF и синхронизация книги сохранили все
  38 сочетаний формата/ориентации.
- В настоящем русском GUI **18081** выбран A1x3 с альбомной ориентацией и нажата
  кнопка создания; в свойствах выбран A0x3 и нажато применение. Дескриптор рамки
  `1C0` и пользовательская линия `241` сохранены. Undo/Redo восстановили полные
  paper entities и реквизиты книги точно. После DXF reopen эти entities и
  метаданные совпали между GUI и отдельным CLI.
- Прочитаны screenshots `additional-formats-create-options.png`,
  `additional-formats-create-configured.png`, `additional-formats-create-result.png`,
  `additional-formats-properties-options.png`, `additional-formats-properties-after-click.png`
  и `additional-formats-gui-complete.png` в `target/coexistence/proof/`.
- Пункт дополнительных форматов закрыт: **61/172**, **111 открыто**.
  A5 и произвольные нетабличные размеры не поддержаны этим инструментом;
  физический принтер и DWG в этой проверке не проверялись. Это не закрывает
  общий нормативный профиль ГОСТ 2.301 и не означает полного соответствия ЕСКД.
  Отложенные 3D-задачи не развиваются и не считаются принятыми.

## Аудит самостоятельных размеров и допусков — 23.11.2026, в работе

- В реальном PDF воспроизведено ошибочное верхнее отклонение `+-0,032`
  при `DIMTP=-0.032`; исправлено формирование единственного знака.
  Регрессия `signed_deviations_keep_one_sign` прошла (1/1).
- Добавлены угловые отклонения/предельные размеры и использование DIMTDEC
  для предельных размеров. Проверки обновлённого рендера выполняются.
- ГОСТ-профиль явно включает пропуск нулевого отклонения (ГОСТ 2.307-2011,
  §6.6); настройка сохраняется в CADCRAFT XDATA размерного стиля.
  Обычный стиль сохраняет прежнее отображение нулевого отклонения.
  Совместимость этой дополнительной настройки со сторонней CAD пока не проверена.
- Обёртка допуска разрешает диаметральное поле соосности и общую базу `А-Б`
  (§6.10 ГОСТ Р 2.308-2023); одиночная база — одна прописная буква.
  Проверки native TOLERANCE и DXF выполняются; полная приёмка ГОСТ не заявляется.
- Полный CI дополнительных форматов остановился на отсутствующем китайском
  переводе `GOST Sheet Formats`. Китайский и русский переводы добавлены;
  проверка `chinese_menus_and_commands_are_fully_translated` прошла (1/1).
  Промежуточный набор размеров прошёл 32/32, включая угловые допуски.
  Проверки последней настройки нулевых отклонений ещё выполняются.
  Счётчик остаётся **61/172**.
- Проверка `cargo test -p cadcraft-engine --lib tolerance` прошла 6/6,
  включая соосность с общей базой и сохранение native TOLERANCE через DXF.
  `cargo clippy -p cadcraft-render -p cadcraft-io -p cadcraft-engine
  --all-targets -- -D warnings` прошёл.
- Последние проверки: 34/34 render dimension tests; DXF-пропуск нулевого
  отклонения с переключением true/false/true — 1/1; соосность — 1/1.
- Реальный CLI выпустил `tolerance-negative-after.pdf`, `tolerance-zero-after.pdf`,
  `tolerance-limits-after.pdf`: pdftotext подтвердил `-0,032/-0,059`,
  отсутствие нулевого отклонения и пределы `12,059/12,032`.
  Прочитан растровый вывод `tolerance-corrections.png`: видны угловые
  отклонения и рамка соосности `⌀0,02 А-Б`. PDF сохранены в
  `target/coexistence/proof/`; GUI-проверка этих последних изменений не проведена.
- Следующий дефект аудита исправляется отдельно: символ выступающего поля
  переносится в отсек первого допуска (§5.14 ГОСТ Р 2.308-2023).
  Длина/положение требуют отдельных теоретически точных размеров;
  неверный параметр `height` ГОСТ-обёртки явно отвергается.
  Нативная legacy-строка высоты остаётся доступной в обычном TOLERANCE.
  Проверки прошли: 26/26 engineering-mark tests, 4/4 native GDT tests,
  Clippy doc/engine all-targets с `-D warnings`; CLI собран.
  Выпущены `projected-zone-after.dxf/pdf`, прочитан PNG страницы:
  символ P находится после `0,1` внутри того же отсека, отдельной строки нет.
  Длина/положение поля и контур выступающей части остаются ручным оформлением.
- Расширяется нативная обёртка требований материала: наряду с M разрешён L
  после допуска и/или базы по §8 ГОСТ Р 2.308-2023. Рендер не дублируется;
  используется существующий native Lmc. Прошли 27/27 tests engineering marks,
  Clippy engine all-targets `-D warnings` и CLI build; реальный CLI выпустил
  `least-material-after.dxf/pdf`. Прочитан PNG: L после допуска и базы.

## Независимые листы и ручные спецификации — 23.11.2026, в работе

- Read-only аудит выявил ограничение свойств независимого листа: UI скрывал
  наименование/обозначение/организацию, хотя engine умеет их менять.
  Для independent-листов UI теперь показывает и отправляет все реквизиты,
  кроме вычисляемого FORMAT. Для общей книги правила наследования не меняются.
  Проверен настоящий русский GUI 18082: поля «Обозначение» и «Наименование»
  изменены на `АБВГ.777` / `Корпус независимый` через кнопку свойств листа;
  прочитан screenshot `independent-sheet-properties-corrected.png`.
  Undo восстановил исходные значения; Redo и DXF reopen сохранили весь словарь
  реквизитов точно. GUI закрыт штатно; proof DXF в `target/coexistence/proof/`.
- Таблица 4.1 ГОСТ Р 2.106-2019 с Изм. №1 прочитана по каталогизированному
  MegaNorm-источнику: графа «Поз.» для «Комплекты» не заполняется.
  Исправление прошло 8/8 tests specification. Реальный CLI создал ручную
  спецификацию без source; отдельный DXF reopen сохранил position:null
  у «Документация»/«Комплекты» и position:1 у «Детали».
- Аудит также выявил незакрытые самостоятельные возможности: дробное количество
  материалов/«Техн.», реквизиты «Формат»/«Зона», CSV/XLSX спецификации,
  отдельный текстовый первый лист формы 2 и условные дополнительные графы.
  Они не объявлены выполненными; 3D-работы остаются отложенными.

### Графы ручной спецификации — проверено
- Добавлены необязательные `format`/`zone` ручных строк и поля в редакторе.
  Старые записи читаются с пустыми графами; 3D-источники не затронуты.
- Регрессия проверяет смену граф, Undo, DXF и расположение в первых двух колонках.
  Первый запуск выявил перенос «А4»/«Б2» из-за ширины узких граф.
  Графы получают стандартную высоту 2,5 мм и расчётную ширину по нативным
  полям 0,5 мм; остальные данные остаются 3,5 мм.
- Прошли 9/9 tests specification, Clippy engine/UI all-targets `-D warnings`,
  desktop/CLI build. Реальный CLI выпустил `manual-specification-columns.dxf/pdf`;
  прочитан PNG: значения находятся в отдельных графах без разрыва строки.
- Настоящий русский GUI 18083 изменил «А4»/«Б2» на «БЧ»/«В3» кнопкой редактора.
  Прочитаны screenshots editor/applied; Undo/Redo и отдельный DXF reopen
  сохранили все строки точно. GUI закрыт штатно.
- При визуальной проверке обнаружен и исправлен выход вертикального «Формат»
  за верхнюю границу таблицы: заголовок использует 2,5 мм. Повторно прошли
  9/9 tests specification и CLI build; финальный PDF создан настоящим CLI,
  PNG прочитан — заголовок целиком внутри своей ячейки.
- Для следующей самостоятельной доработки прочитан §4.2.17.6 ГОСТ Р 2.106-2019
  с Изм. №1 (Контур): материалы требуют количество с единицами; допустимы
  «Техн.» или приблизительное количество с «Приб. кол.» в примечании.
  Текущее целое quantity этого ещё не покрывает; 3D не требуется.

### Количества материалов ручной спецификации — runtime проверен
- По §4.2.17.6 добавлены дробное числовое `quantity`, `unit` и строка «Техн.»
  для раздела «Материалы». В остальных разделах остаётся целое количество;
  единицы там не принимаются. Существующие целые значения и DXF читаются.
- Дробные значения печатаются с запятой; единицы хранятся отдельно.
  Первый реальный PDF выявил недопустимый перенос числа/«Техн.» на несколько
  строк. Исправление использует 2,5 мм в графе «Кол.» и переносит единицы
  в «Примечание», как разрешает §4.2.17.6 для бумажной спецификации.
  Число не разбивается и не округляется: если оно не помещается даже при
  2,5 мм, команда отказывает атомарно с запросом проверки точности.
- Редактор получает текстовый ввод количества, допускающий запятую и «Техн.»,
  и отдельное поле единиц; окончательная проверка остаётся в engine.
- Прошли 11/11 tests specification, Clippy engine/UI all-targets `-D warnings`
  и desktop/CLI build. Финальный реальный PDF прочитан: «Техн.» и `0,125`
  целиком в «Кол.», «кг» в «Примечание».
- Настоящий русский GUI 18084 принял ввод `0,25`; engine сохранил число 0.25.
  Прочитаны screenshots editor/applied. Undo вернул 0.125, Redo и DXF reopen
  сохранили все строки/единицы/«Техн.» точно. GUI закрыт штатно.
- Дополнительный случай атомарного отказа на слишком длинном числе прошёл
  (1/1). Полный пункт спецификаций и 3D-задачи остаются открытыми.

### Разделение результатов нормоконтроля — проверено
- Реальный standalone CLI: `setvar INSUNITS=1`, `dimstyle GOST DIMTXT=1`,
  затем `gost.check`. Получены error `units.not_mm`, warning
  `dimension.preset.text_height` и четыре предупреждения пустых реквизитов.
- Счётчики 1 error / 5 warnings совпали с findings; 5 manualChecks находятся
  отдельно. `automaticChecksPassed:false`, `status:manual_review_required`.
  Это проверка классификации, не подтверждение полноты нормоконтроля/ЕСКД.

### Переход к проблемному объекту — проверено
- Настоящий русский GUI 18085: созданы совпадающие LINE на GOST1,
  `gost.check` вернул `geometry.duplicate`, handles 183/185.
- После обновления отчёта кнопка «Показать проблему» выделила ровно 183/185,
  приблизила вид; полные native entities остались идентичными. Изменились
  только selection/view. Прочитан `norm-navigation-selected-final.png`.
- После удаления 185 старый запрос навигации явно отказал `no longer exists`;
  полный drawing.inspect до/после отказа идентичен. GUI закрыт штатно.
- Проверка навигации не означает полный нормативный охват пересечений.

### Экспорт нормоконтроля — проверено
- `gost.check.export {"path":"..."}` сохраняет свежий JSON, включая профиль,
  ошибки, предупреждения, ручные проверки и ограничения; не сертификат ЕСКД.
- CLI: после предыдущей проверки изменён INSUNITS; экспорт содержит новую
  ошибку и в точности совпадает с последующим gost.check (204480 bytes).
- Русский GUI 18086: настоящая кнопка «Экспорт отчёта JSON» записала
  `target/coexistence/proof/norm-report-gui.json`; содержимое совпало
  с актуальным gost.check, включая 5 manualChecks. Полный drawing.inspect
  до/после идентичен. Screenshot: `norm-export-dialog.png`. GUI закрыт штатно.
- Clippy engine/UI all-targets -D warnings и desktop/CLI build прошли.
- WASM delivery использует существующий host hook; браузерный runtime не проверен.

### CSV/XLSX спецификации — проверено
- Добавлена команда `gost.specification.export {handle,path}` для CSV/XLSX
  из актуальных неразбитых строк; экспорт не требует 3D-источника.
- Native CLI создал `target/spec-exchange.csv` и `.xlsx`.
  Независимый разбор CSV и ZIP/XML XLSX подтвердил `Масло; марка "А"`,
  `0,125`, `кг`; формулы в XLSX отсутствуют, ячейки записаны как текст.
- Русский GUI 18089: кнопка экспорта записала `target/spec-gui.xlsx`.
  Независимый ZIP/XML-разбор подтвердил `Масло`, `0,125`, `кг`;
  полный drawing.inspect до/после идентичен. Прочитан `target/spec-export-ui.png`.
  GUI закрыт штатно. Desktop build и engine/UI clippy all-targets прошли.
- Запись отчёта нормоконтроля переведена на существующий atomic writer.

### Проверка свойств линий — в работе
- Проверка named GOST layers дополнена `entity.lineOverrides`: явная толщина,
  тип линии и индивидуальный ltscale сравниваются с соглашением слоя.
- Регрессионный тест проверил шесть независимых комбинаций, включая ByBlock,
  ByLayer и допустимые явные 0,70 мм/Continuous; документ не меняется.
- Это предупреждение об отклонении от профиля, не доказательство нарушения
  ГОСТ: назначение линии и свойства конкретного вхождения блока требуют проверки.
- Добавляются space/handles для прямых объектов model/layout; члены block
  definitions намеренно не предлагают переход к неоднозначному вхождению.

### Свойства линий во вхождениях блоков — в проверке
- Добавлен bounded обход кривых model/layout через вложенные INSERT:
  слой 0, ByLayer/ByBlock, LWDEFAULT и накопленный ltscale/LTSCALE.
- Отчёт `entity.blockLineProperties` содержит внешнюю вставку для перехода
  и `memberHandle` для внутренней кривой; определения не оцениваются
  как самостоятельные вхождения.
- Геометрия не разворачивается и не копируется; бюджет 20 000 посещений,
  ограничение глубины MAX_BLOCK_DEPTH. Превышение означает неполную проверку.
- Первый прогон: 20 профильных тестов прошли, включая вложенное наследование,
  компенсацию ltscale, переход к вставке без изменения документа и цикл.
- Clippy потребовал выделить проверку individual overrides из run_check;
  исправлено без подавления lint. Повторная проверка и печатная проба выполняются.
- Plot styles, viewport overrides, clipping и назначение линий не сертифицируются.
- Повторно прошли 20/20 профильных тестов, engine clippy all-targets
  с `-D warnings` и сборка CLI.
- Реальный CLI: `entity.blockLineProperties` обнаружил ByBlock 0,13 мм
  вместо 0,70 мм у member 184 во вставке 185 на GOST1; после исправления
  предупреждение исчезло. PDF при 300 dpi дал 2 и 8 чёрных пикселей
  толщины соответственно. Прочитан `target/block-stroke-after.png`.
- Отдельная CLI-проба слоя 0 + ByBlock унаследовала GOST-HIDDEN/0,25 мм:
  ltscale 2 обнаружен, после 1 предупреждение исчезло.
- PDF hidden-line дал штрихи 47–49 px при 300 dpi (4 мм ≈47,24 px).
  Первая проба сохраняла явный GOST-OUTLINE на member, поэтому смена
  слоя INSERT верно не устранила предупреждение; исправлена проба, не checker.
- Полный пункт проверки линий остаётся открыт: plot-style и viewport
  переопределения, клиппинг и нормативная семантика не приняты.
- Native DXF-проба `target/block-lines-roundtrip.dxf`: после повторного
  открытия полностью совпал occurrence finding (слой, тип, 0,25 мм,
  ltscale 2, memberHandle и handle внешней вставки).

### Следующие самостоятельные 2D-доработки — интегрированы, в проверке
- Добавлена форма 2 первого текстового листа (185×40 мм) с отдельным
  сохранённым кодом формы; создание, свойства листа и графическая книга
  разделяют независимые текстовые и автоматические графические листы.
- Добавлена номинальная paper-height проверка TEXT/MTEXT с вложенными
  преобразованиями и явными ограничениями охвата; модельный текст не
  трактуется как бумажный без видового экрана.
- Добавлены предупреждения о выбранных plot tables с переопределениями
  strokes и о неразрешимой выбранной таблице. Это предупреждение о риске,
  не доказательство применения каждого стиля к конкретному объекту.
- Полный CI предыдущего запуска: fmt/workspace clippy прошли; при линковке
  autosave_failure получен ld Bus error. На диске было только 90 МБ свободно.
  Пользователь разрешил очистку target/debug/deps и периодическую очистку
  устаревшего сборочного кеша; исходники и PDF/DXF-доказательства сохраняются.
- Полный CI после очистки кеша остановлен без результата: за время
  пересборки интегрированы новые самостоятельные доработки. Для их приёмки
  запущены targeted engine/UI GOST tests, clippy и сборка CLI/desktop.
  Полный CI не объявляется прошедшим.
- Первый targeted engine-прогон: 98/101. Исправлены три тестовых сценария:
  дата, не помещавшаяся в 9-мм ячейку по существующему strict-fit контракту;
  изменение не того листа в plotting-пробе; точное сравнение floating-point 4 мм.
- Повторный engine GOST-прогон: 101/101; engine clippy all-targets
  с `-D warnings` прошёл. CLI/GUI-приёмка новых доработок ещё выполняется.
- Реальный CLI формы 2: независимое создание, A4→A3, сохранение handle,
  Undo/Redo, корректный набор primary fields, PDF и DXF reopen/book sync
  прошли. Прочитан `form2-native.png`; GUI-проверка ещё ожидается.
- Реальный CLI text-height: 2,5×1,6=4 мм обнаружены; `properties.set scale:2`
  дал 5 мм и убрал предупреждение. DXF reopen сохранил результат.
  Прочитан `text-height-native.png`: высота прописной П — 30 px при 150 dpi
  (5 мм≈29,53 px). Габарит всего слова больше из-за нижних элементов строчных.
- Plot-style проба: выбранная таблица с Color_7=0,13 мм дала предупреждение;
  выбор None убрал его. PDF измерены при 150 dpi: 1 px против 4 px для 0,70 мм.
  Отсутствующая выбранная таблица отдельно дала sheet.plotStyleUnavailable.
- PDF/DXF-доказательства находятся в `target/coexistence/proof/`.
  Первые текстовые пробы исправлены по публичному API: `scale`, не
  несуществующие scaleX/scaleY; затем текст размещён внутри листа, а не за его краем.
- Дополнительно текущий CLI выпустил 47 PDF: все 24 поддерживаемых формата,
  обе ориентации кроме запрещённой альбомной A4. Размеры MediaBox независимо
  сверены с табличными миллиметрами: отклонение менее 0,02 мм.
  На A4 контрольный отрезок 20 мм при 300 dpi занимает 20,659 мм по внешним
  чёрным границам, включая окончания штриха. Файлы: `Proof-*.pdf` и
  `paper-scale-actual.png` в каталоге доказательств. Физический принтер и
  настройки масштабирования его драйвера этой проверкой не охвачены.
- UI GOST tests: 13/13; UI clippy all-targets с `-D warnings` и desktop build
  прошли. Реальный GUI 18090: создание формы 2 кнопкой с обозначением
  АБВГ.003 ПЗ, названием «Описание» и нумерацией 3/5; прочитан
  `form2-gui-created.png`. Отдельно свойства существующего листа изменили
  обозначение на АБВГ.002 ПЗ, сохранив форму 2 и нумерацию 7/9.
  Undo/Redo и независимый CLI DXF reopen/book sync прошли; прочитан
  `form2-gui-applied.png`. Оба окна закрыты штатно.
  Отдельный подпункт формы 2 принят; полный охват основных надписей не заявлен.

### Русификация свойств листа — проверена отдельная доработка
- В реальном редакторе устранены Date, Sheet, SHEETS, Title,
  EXTRA_ROLE_LABEL и неверное разложение REV1_DATE/REV1_SIGNATURE.
  Подписи инвентарных граф больше не обходят собственные локализованные названия.
- Первый i18n-прогон выявил два отсутствовавших перевода команд экспорта
  отчёта и спецификации; добавлены русские и китайские названия.
  Повторный прогон: 19 passed, 1 ignored; desktop build прошёл.
- Прочитаны `sheet-labels-localized-top.png` и
  `sheet-labels-localized-bottom.png` из каталога доказательств:
  даты, реквизиты, поля изменений и подписи отображаются по-русски.
  Полный `drawing.inspect` до/после открытия и прокрутки идентичен.
  GUI закрыт штатно. Общая русификация проекта остаётся открытой.

### Пакетный и многостраничный PDF — проверено существующее поведение
- Использован существующий `exportpdf`, без новой параллельной реализации.
  Явный список `Extended, Text, GOST1, Continuation` сохранил порядок 4/3/1/2
  по независимым текстовым меткам. `layouts:"all"` также выпустил четыре страницы.
- Размеры отдельных страниц: 297×630, 210×297, 210×297 и 420×297 мм.
  В книге одновременно работают формы 1, 2 и 2a; независимый текстовый лист
  не включается в графическую нумерацию. Полный drawing.inspect до/после
  экспорта совпал.
- `batch-mixed-pages.pdf`, `batch-all-pages.pdf`, исходный
  `batch-mixed-pages.dxf` и четыре `batch-page-*.png` сохранены в каталоге
  доказательств. Все четыре растровые страницы просмотрены вместе.
  Кириллические метки сверены через независимый pdftotext.
  Проверен CLI/JSON путь; существующий native file picker не проверялся.

### Каталог материалов и параметрические 2D-изделия — интегрированы, в проверке
- Добавлены drawing-local каталог пользовательских материалов и отдельный
  редактор. Применение обозначения делегируется книге листов; свойства
  не используются для вычисления массы или изменения 3D-источников.
- Добавлены native 2D-изображения болта, гайки, шайбы и общего подшипника
  по явно введённым размерам, с редактированием и сохранёнными параметрами.
  Это не каталог типоразмеров и не заявление о пригодности для изготовления.
- Статус ГОСТ 2.315-68 и ГОСТ 2.420-69 «Действует» проверен в каталоге
  ФГБУ «Институт стандартизации»:
  https://www.gostinfo.ru/catalog/Details?id=3b62896e-afd0-4f3a-8d7f-88dee62898ef
  и https://www.gostinfo.ru/catalog/Details?id=983dd095-9660-498f-9ab8-39fc20ff92d1 .
  Соответствие всех изображений таблицам этих стандартов пока не принято.
- В существующую библиотеку технических требований добавлены отдельные
  шаблоны покрытия всех/обозначенных поверхностей и исключений, твердости
  и глубины обработки. Основание — §§4–5 ГОСТ 2.310-2022:
  https://meganorm.ru/Data/791/79159.pdf . Свойства задаёт конструктор;
  графические обозначения зон обработки этим изменением не автоматизированы.
- Первая компиляция выявила перенос полей из Arc в тесте и время жизни
  текущего пространства листа; исправлено. Engine-прогон: 114/115.
  Оставшийся тест содержал длинные надписи в 15-мм графе массы; заменены
  разными явно заданными числами без изменения проверки сохранности массы.
  Исправленный engine-тест прошёл; GUI-тест применения материала прошёл,
  i18n: 19 passed / 1 ignored. Engine/UI clippy all-targets с `-D warnings`
  и сборки desktop/CLI прошли после удаления запрещённого unreachable.
- Реальный CLI создал четыре изделия, каталог и семь требований без модели;
  независимое открытие DXF сохранило все параметры, материал и ручную массу.
  PDF `standalone-libraries.pdf` растеризован и просмотрен.
- Русский GUI сохранил пользовательский материал и применил «Сталь 20»,
  не изменив массу 0,5. В редакторе болта длина изменена 40→55;
  handle 31A сохранён, Undo/Redo и независимое открытие GUI-DXF проверены.
  Доказательства: `target/coexistence/proof/standalone-libraries*`,
  `materials-gui-filled.png`, `fastener-gui-edit.png`.
  Полные пункты нормативных обозначений обработки и библиотеки изделий
  остаются открытыми: графические зоны обработки и каталог типоразмеров
  этой проверкой не реализованы.
- Итоговый интеграционный прогон после исправлений: 115/115 engine GOST
  и 18/18 GUI GOST тестов прошли.
- Следующий незакрытый участок: полка линии-выноски с показателями свойств
  локальной обработки по таблице 3, пункту 4 ГОСТ 2.310-2022.
  Границы участков и определяющие размеры остаются самостоятельной ручной
  геометрией; автоматическое определение поверхностей не планируется.
- `gost.treatment` реализован как native INSERT с явным текстом, полкой,
  тонкой выноской и стрелкой; правка сохраняет handle и transform.
  Engine: 5/5, GUI: 4/4; i18n: 19 passed / 1 ignored;
  engine/UI clippy all-targets и desktop/CLI build прошли.
- Настоящие CLI/PDF/DXF и русский GUI проверены: текст изменён на
  «40...50 HRC», transform не изменён, Undo/Redo и независимое открытие
  GUI-DXF сохранили параметры. Прочитаны `local-treatment.png` и
  `local-treatment-gui.png`; файлы в `target/coexistence/proof/`.
  Общий пункт покрытий/термообработки не закрыт: ручные границы и размеры
  зоны, нормативные исключения и полнота оформления ещё требуют проверки.
- Для следующей проверки границ обработки прочитан скан таблицы 1
  ГОСТ 2.303-68 (Стандартинформ, август 2007), строка 6:
  утолщённая штрихпунктирная линия имеет толщину s/2…2s/3,
  штрих 3…8 мм и промежуток 3…4 мм. Данные и происхождение внесены
  в каталог как secondary-hosted scan, не как официальная доставка.
  Проверка последующих поправок и нормативная приёмка не объявлены.
- `gost.setup` теперь создаёт слой и тип линии `GOST-TREATMENT`:
  штрих 5 мм, промежуток 3,5 мм, точка; толщина s/2 (0,35 мм при s=0,7).
  Единый выбор ширины используется установкой профиля и обоими проверяющими
  обходами свойств линий. 31 профильный тест, engine clippy и CLI build прошли.
- Реальный PDF при 300 dpi: граница 0,35 мм дала 4 пикселя, контур 0,7 мм —
  8 пикселей; рисунок штрихов просмотрен. Native DXF reopen и нормоконтроль
  сохранили соглашение слоя без ложного предупреждения переопределения.
  Конец пробного отрезка попал на точку: native шаблон не обеспечивает
  окончания штрихом автоматически. Ручная проверка концов явно документирована;
  полное соответствие границы этим пресетом не заявлено.
- Добавлена проверка `line.treatmentEndpoint`: прямой плоский LINE слоя
  GOST-TREATMENT на бумажном листе 1:1 проверяется на окончание штрихом.
  Адрес содержит пространство и handle; геометрия не меняется.
  Вложенные/модельные/viewport-контексты и пересечения не проверяются.
- Регрессия прошла: точка, промежуток, точная граница периода, конец штриха
  и индивидуальный ltscale. Engine clippy all-targets и CLI build прошли.
  Реальный CLI нашёл конец 60-мм отрезка вне штриха; после изменения длины
  на 53 мм предупреждение исчезло. Исправленный PDF просмотрен,
  повторное открытие DXF сохранило исправление.
  Доказательства: `treatment-boundary-corrected.*` в каталоге proof.
