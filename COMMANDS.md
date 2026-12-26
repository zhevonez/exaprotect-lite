# ExaProtect Lite — Pumpkin Market Commands (EN / RU)

---

## 1. Inspect
- **COMMAND:** `exaprotect inspect [x y z]`
- **ALIASES:** `ep inspect, ep i, exaprotect i`
- **PERMISSION NODE:** `ExaProtect:inspect`
- **DESCRIPTION (American English):** Toggle interactive block inspector mode (left-click a block or right-click a face/container to view its history), or inspect specific coordinates directly.
- **DESCRIPTION (Russian):** Включает или выключает интерактивный режим инспектора (ЛКМ по блоку или ПКМ по грани/контейнеру для просмотра истории), либо проверяет указанные координаты напрямую.

## 2. Lookup
- **COMMAND:** `exaprotect lookup <u: r: t: a: b:>`
- **ALIASES:** `ep lookup, ep l, exaprotect l`
- **PERMISSION NODE:** `ExaProtect:lookup`
- **DESCRIPTION (American English):** Search block, container, and anti-grief history using up to 5 filters: user (`u:`), radius (`r:`), time (`t:`), action (`a:`), and block/item wildcard (`b:`).
- **DESCRIPTION (Russian):** Ищет историю блоков, контейнеров и анти-гриф событий по фильтрам (до 5 штук): игрок/источник (`u:`), радиус (`r:`), период (`t:`), действие (`a:`) и блок/предмет с масками (`b:`).

## 3. Near
- **COMMAND:** `exaprotect near [radius]`
- **ALIASES:** `ep near, ep n, exaprotect n`
- **PERMISSION NODE:** `ExaProtect:lookup`
- **DESCRIPTION (American English):** Run a quick lookup of recent block and container changes around your current position using the default or specified radius.
- **DESCRIPTION (Russian):** Быстрый поиск недавних изменений блоков и контейнеров вокруг вашей текущей позиции в заданном радиусе или радиусе по умолчанию.

## 4. Page
- **COMMAND:** `exaprotect page <number>`
- **ALIASES:** `ep page, ep p, exaprotect p`
- **PERMISSION NODE:** `ExaProtect:use`
- **DESCRIPTION (American English):** Switch to another page of your last inspector or lookup query results.
- **DESCRIPTION (Russian):** Переключает страницу результатов последнего запроса инспектора или поиска.

## 5. Teleport
- **COMMAND:** `exaprotect tp <x> <y> <z>`
- **ALIASES:** `ep tp`
- **PERMISSION NODE:** `ExaProtect:lookup`
- **DESCRIPTION (American English):** Teleport to the block coordinates of a logged history entry (also triggered automatically by clicking coordinates in chat).
- **DESCRIPTION (Russian):** Телепортирует к координатам записи из истории (также срабатывает автоматически при клике по координатам в чате).

## 6. Status
- **COMMAND:** `exaprotect status`
- **ALIASES:** `ep status`
- **PERMISSION NODE:** `ExaProtect:admin`
- **DESCRIPTION (American English):** Display binary journal storage metrics, disk usage, pending write buffer size, interned tables, and active inspector count.
- **DESCRIPTION (Russian):** Показывает статистику бинарного журнала: объём на диске, число регионов, состояние буфера записи, таблицы интернирования и количество активных инспекторов.

## 7. Flush
- **COMMAND:** `exaprotect flush`
- **ALIASES:** `ep flush`
- **PERMISSION NODE:** `ExaProtect:admin`
- **DESCRIPTION (American English):** Immediately flush all buffered in-memory journal records to disk.
- **DESCRIPTION (Russian):** Принудительно сбрасывает все накопленные в памяти записи журнала на диск.

## 8. Purge
- **COMMAND:** `exaprotect purge <duration>`
- **ALIASES:** `ep purge`
- **PERMISSION NODE:** `ExaProtect:admin`
- **DESCRIPTION (American English):** Permanently delete journal records older than the specified duration (for example, `30d` or `7d`) and compact region files.
- **DESCRIPTION (Russian):** Навсегда удаляет записи журнала старше указанного периода (например, `30d` или `7d`) и сжимает регион-файлы.

## 9. Reload
- **COMMAND:** `exaprotect reload`
- **ALIASES:** `ep reload`
- **PERMISSION NODE:** `ExaProtect:admin`
- **DESCRIPTION (American English):** Reload `config.json` and localization files without restarting the server.
- **DESCRIPTION (Russian):** Перезагружает `config.json` и файлы локализаций без перезапуска сервера.

## 10. Language
- **COMMAND:** `exaprotect lang [auto|locale]`
- **ALIASES:** `ep lang`
- **PERMISSION NODE:** `ExaProtect:use`
- **DESCRIPTION (American English):** Change your personal plugin display language (`en_us`, `ru_ru`, or `auto`).
- **DESCRIPTION (Russian):** Меняет личный язык отображения сообщений плагина (`en_us`, `ru_ru` или `auto`).

## 11. Help
- **COMMAND:** `exaprotect help`
- **ALIASES:** `ep help`
- **PERMISSION NODE:** `ExaProtect:use`
- **DESCRIPTION (American English):** Display the list of ExaProtect commands available to your permission level.
- **DESCRIPTION (Russian):** Показывает список команд ExaProtect, доступных для вашего уровня прав.

## 12. About
- **COMMAND:** `exaprotect about`
- **ALIASES:** `ep about`
- **PERMISSION NODE:** `ExaProtect:use`
- **DESCRIPTION (American English):** Show ExaProtect version, author, and plugin information.
- **DESCRIPTION (Russian):** Показывает версию, автора и общую информацию о плагине ExaProtect.
