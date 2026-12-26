pub const EN_US: &str = r#"{
  "cmd": {
    "reload": { "ok": "&aExaProtect config and locales reloaded." },
    "lang": {
      "auto": "&aLanguage set to auto-detect.",
      "set": "&aLanguage switched to &b{locale}&a."
    }
  },
  "help": {
    "inspect": "Toggle block inspector mode or inspect coordinates (x y z)",
    "lookup": "Search history: u:<player> r:<radius> t:<time> a:<action> b:<block>",
    "near": "Quickly search recent changes nearby (/ep near [radius])",
    "page": "View another page of your last inspect/lookup results",
    "tp": "Teleport to coordinates from a lookup entry",
    "status": "Show journal storage and buffer statistics",
    "flush": "Force-flush memory buffer to disk immediately",
    "purge": "Delete journal records older than given duration (e.g. 30d)",
    "reload": "Reload plugin configuration and locales",
    "lang": "Change your personal display language",
    "about": "Show plugin version and information"
  },
  "inspect": {
    "enabled": "&aInspector mode &lENABLED&a. Left-click a block to inspect it, right-click to inspect adjacent/container blocks.",
    "disabled": "&eInspector mode &lDISABLED&e.",
    "actionbar": "&6&lExaProtect &8| &eInspector Active &7(LMB: block, RMB: adjacent)",
    "header": "&8----- &6ExaProtect &8| &7({x}, {y}, {z}) &8-----",
    "empty": "&7No logged history found at &f({x}, {y}, {z})&7.",
    "invalid_coords": "&cInvalid coordinates. Usage: &f/ep inspect <x> <y> <z>"
  },
  "lookup": {
    "header": "&8----- &6ExaProtect Lookup &8| &7{summary} &8-----",
    "empty": "&7No matching records found for &f{summary}&7.",
    "usage": "&cSpecify at least one filter: &fu:<player> r:<radius> t:<time> a:<action> b:<block>",
    "invalid_token": "&cUnknown filter token: &f{token}&c. Use u:, r:, t:, a:, or b:.",
    "unknown_player": "&cPlayer or actor &f{player}&c was not found in the journal.",
    "unknown_block": "&cNo logged records match block/target &f{block}&c.",
    "invalid_radius": "&cInvalid radius &f{value}&c. Use a positive number (max {max}) or 'global'.",
    "radius_global_denied": "&cOnly administrators can use &fr:global&c.",
    "radius_clamped": "&eRadius clamped to configured maximum (&f{max}&e).",
    "invalid_time": "&cInvalid duration &f{value}&c. Examples: 30m, 2h, 7d.",
    "invalid_action": "&cUnknown action &f{value}&c. Valid: break, place, open, interact, explosion, burn, bucket, hopper, sign, lectern, armor, container, block.",
    "scan_limited": "&eScan safety cap reached (&f{regions}&e regions, &f{bytes}&e). Narrow your radius or time filter for complete results.",
    "failed": "&cFailed to query journal: &f{error}"
  },
  "page": {
    "none": "&cYou have no recent inspect or lookup results to paginate.",
    "invalid": "&cInvalid page number: &f{value}&c."
  },
  "tp": {
    "done": "&aTeleported to &f({x}, {y}, {z})&a.",
    "invalid_coords": "&cInvalid coordinates. Usage: &f/ep tp <x> <y> <z>"
  },
  "flush": {
    "done": "&aFlushed &f{count} &abuffered records to disk.",
    "failed": "&cFailed to flush journal: &f{error}"
  },
  "status": {
    "header": "&8----- &6ExaProtect Status &8-----",
    "storage": "&7Disk: &f{records} &7records across &f{regions} &7regions (&f{worlds} &7worlds), &e{bytes}",
    "buffer": "&7Memory buffer: &f{buffered} &7pending records &8(flush every {ticks}t, budget {budget}/tick)",
    "tables": "&7Interned tables: &f{actors} &7actors, &f{symbols} &7symbols",
    "inspectors": "&7Active inspectors: &a{count}",
    "failed": "&cFailed to read journal status: &f{error}"
  },
  "purge": {
    "invalid_duration": "&cInvalid duration &f{value}&c. Example: /ep purge 30d",
    "done": "&aPurged &f{removed} &aold records (&f{kept} &akept, &f{rewritten} &afiles compacted, &f{deleted} &aempty files removed).",
    "failed": "&cPurge failed: &f{error}"
  },
  "action": {
    "place": "placed",
    "break": "broke",
    "open": "opened",
    "interact": "interacted with",
    "burn": "burned",
    "destroy": "destroyed",
    "explode": "exploded",
    "bucket_empty": "emptied",
    "bucket_fill": "filled",
    "hopper_out": "pulled",
    "hopper_in": "inserted",
    "sign_edit": "wrote sign",
    "lectern_take": "took book",
    "armor_stand": "edited armor stand"
  },
  "entry": {
    "time_now": "now",
    "time_ago": "{time} ago"
  },
  "hover": {
    "entry": "&7Time: &f{utc}\n&7Target: &b{raw_target}\n&7Pos: &f({x}, {y}, {z})",
    "tp": "&eClick to teleport to &f({x}, {y}, {z})"
  },
  "paginator": {
    "prev": "&6[« Prev]",
    "next": "&6[Next »]",
    "page": " &8| &7Page &e{page}&7/{total} &8| ",
    "prev_hover": "&7Click for previous page",
    "next_hover": "&7Click for next page"
  }
}"#;

pub const RU_RU: &str = r#"{
  "cmd": {
    "reload": { "ok": "&aКонфигурация и переводы ExaProtect перезагружены." },
    "lang": {
      "auto": "&aВключено автоопределение языка.",
      "set": "&aЯзык изменён на &b{locale}&a."
    }
  },
  "help": {
    "inspect": "Режим инспектора блоков или проверка координат (x y z)",
    "lookup": "Поиск: u:<игрок> r:<радиус> t:<время> a:<действие> b:<блок>",
    "near": "Быстрый поиск изменений рядом (/ep near [радиус])",
    "page": "Открыть страницу последних результатов инспектора/поиска",
    "tp": "Телепорт к координатам записи из поиска",
    "status": "Статистика журнала, регионов и буфера в памяти",
    "flush": "Принудительно сбросить буфер журнала на диск",
    "purge": "Удалить записи старше указанного срока (например, 30d)",
    "reload": "Перезагрузить конфиг и переводы",
    "lang": "Изменить личный язык интерфейса",
    "about": "Информация о версии плагина"
  },
  "inspect": {
    "enabled": "&aРежим инспектора &lВКЛЮЧЁН&a. ЛКМ — история блока, ПКМ — соседний блок или контейнер.",
    "disabled": "&eРежим инспектора &lВЫКЛЮЧЕН&e.",
    "actionbar": "&6&lExaProtect &8| &eИнспектор активен &7(ЛКМ: блок, ПКМ: соседний)",
    "header": "&8----- &6ExaProtect &8| &7({x}, {y}, {z}) &8-----",
    "empty": "&7История для блока &f({x}, {y}, {z}) &7не найдена.",
    "invalid_coords": "&cНекорректные координаты. Формат: &f/ep inspect <x> <y> <z>"
  },
  "lookup": {
    "header": "&8----- &6ExaProtect Поиск &8| &7{summary} &8-----",
    "empty": "&7Подходящих записей по фильтру &f{summary} &7не найдено.",
    "usage": "&cУкажите хотя бы один фильтр: &fu:<игрок> r:<радиус> t:<время> a:<действие> b:<блок>",
    "invalid_token": "&cНеизвестный токен фильтра: &f{token}&c. Используйте u:, r:, t:, a: или b:.",
    "unknown_player": "&cИгрок или актор &f{player} &cне найден в журнале.",
    "unknown_block": "&cВ журнале нет записей с блоком/целью &f{block}&c.",
    "invalid_radius": "&cНекорректный радиус &f{value}&c. Укажите число (макс. {max}) или 'global'.",
    "radius_global_denied": "&cФильтр &fr:global &cдоступен только администраторам.",
    "radius_clamped": "&eРадиус ограничен максимумом конфига (&f{max}&e).",
    "invalid_time": "&cНекорректное время &f{value}&c. Примеры: 30m, 2h, 7d.",
    "invalid_action": "&cНеизвестное действие &f{value}&c. Доступны: break, place, open, interact, explosion, burn, bucket, hopper, sign, lectern, armor, container, block.",
    "scan_limited": "&eДостигнут лимит сканирования (&f{regions}&e рег., &f{bytes}&e). Сузьте радиус или время для полного результата.",
    "failed": "&cОшибка при чтении журнала: &f{error}"
  },
  "page": {
    "none": "&cУ вас нет сохранённых результатов инспектора или поиска.",
    "invalid": "&cНекорректный номер страницы: &f{value}&c."
  },
  "tp": {
    "done": "&aТелепортация на &f({x}, {y}, {z})&a.",
    "invalid_coords": "&cНекорректные координаты. Формат: &f/ep tp <x> <y> <z>"
  },
  "flush": {
    "done": "&aСброшено на диск &f{count} &aзаписей из буфера.",
    "failed": "&cОшибка сброса журнала: &f{error}"
  },
  "status": {
    "header": "&8----- &6Статус ExaProtect &8-----",
    "storage": "&7Диск: &f{records} &7записей в &f{regions} &7регионах (&f{worlds} &7миров), &e{bytes}",
    "buffer": "&7Буфер в памяти: &f{buffered} &7записей &8(сброс каждые {ticks}t, бюджет {budget}/тик)",
    "tables": "&7Таблицы интернирования: &f{actors} &7акторов, &f{symbols} &7символов",
    "inspectors": "&7Активных инспекторов: &a{count}",
    "failed": "&cНе удалось получить статистику журнала: &f{error}"
  },
  "purge": {
    "invalid_duration": "&cНекорректная длительность &f{value}&c. Пример: /ep purge 30d",
    "done": "&aУдалено &f{removed} &aустаревших записей (осталось &f{kept}&a, переписано файлов: &f{rewritten}&a, удалено пустых: &f{deleted}&a).",
    "failed": "&cОшибка очистки журнала: &f{error}"
  },
  "action": {
    "place": "поставил",
    "break": "сломал",
    "open": "открыл",
    "interact": "взаимодействовал с",
    "burn": "сгорел",
    "destroy": "разрушен",
    "explode": "взорвал",
    "bucket_empty": "разлил",
    "bucket_fill": "набрал",
    "hopper_out": "забрала",
    "hopper_in": "положила",
    "sign_edit": "написал на табличке",
    "lectern_take": "забрал книгу",
    "armor_stand": "изменил стойку"
  },
  "entry": {
    "time_now": "сейчас",
    "time_ago": "{time} назад"
  },
  "hover": {
    "entry": "&7Время: &f{utc}\n&7Цель: &b{raw_target}\n&7Координаты: &f({x}, {y}, {z})",
    "tp": "&eНажмите для телепорта к &f({x}, {y}, {z})"
  },
  "paginator": {
    "prev": "&6[« Назад]",
    "next": "&6[Далее »]",
    "page": " &8| &7Стр. &e{page}&7/{total} &8| ",
    "prev_hover": "&7Перейти на предыдущую страницу",
    "next_hover": "&7Перейти на следующую страницу"
  }
}"#;
