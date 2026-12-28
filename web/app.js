/* Local web UI for the stateful PEP registry. Vanilla JS, no external dependencies. */
(() => {
'use strict';

// ===========================================================================
// i18n: compact inline dictionary  key: [uk, en]
// ===========================================================================
const STR = {
  'doc.title': ['Реєстр публічних осіб', 'Public officials registry'],

  'nav.dashboard': ['Головна панель', 'Dashboard'],
  'nav.registry': ['Реєстр ПЕП', 'PEP Registry'],
  'nav.history': ['Історія перевірок', 'Check History'],
  'nav.related': ['Пов’язані особи', 'Related Persons'],
  'nav.settings': ['Налаштування', 'Settings'],
  'nav.help': ['Довідка', 'Help'],

  'title.dashboard': ['Головна панель', 'Dashboard'],
  'title.registry': ['Реєстр ПЕП', 'PEP Registry'],
  'title.history': ['Історія перевірок', 'Check History'],
  'title.related': ['Пов’язані особи', 'Related Persons'],
  'title.settings': ['Налаштування', 'Settings'],

  'offline.note': ['Сервер недоступний', 'Server unavailable'],

  'common.cancel': ['Скасувати', 'Cancel'],
  'common.close': ['Закрити', 'Close'],
  'common.save': ['Зберегти', 'Save'],
  'common.saving': ['Збереження…', 'Saving…'],
  'common.delete': ['Видалити', 'Delete'],
  'common.edit': ['Редагувати', 'Edit'],
  'common.copy': ['Копіювати', 'Copy'],
  'common.refresh': ['Оновити', 'Refresh'],
  'common.loading': ['Завантаження…', 'Loading…'],
  'common.loadError': ['Не вдалося завантажити: {msg}', 'Failed to load: {msg}'],

  'trig.manual': ['Вручну', 'Manual'],
  'trig.auto': ['Авто', 'Auto'],
  'trig.url': ['За URL', 'From URL'],
  'trig.import': ['Імпорт XML', 'XML import'],

  'status.new': ['Новий', 'New'],
  'status.updated': ['Оновлений', 'Updated'],
  'status.verified': ['Перевірений', 'Verified'],
  'status.missing': ['Відсутній у джерелі', 'Missing from source'],
  'status.done': ['Успішно', 'Done'],
  'status.partial': ['Частково', 'Partial'],
  'status.error': ['Помилка', 'Error'],
  'status.running': ['Виконується', 'Running'],
  'status.skipped': ['Пропущено', 'Skipped'],
  'status.pending': ['Очікує', 'Pending'],

  'cat.national': ['Національний ПЕП', 'National PEP'],
  'cat.foreign': ['Іноземний ПЕП', 'Foreign PEP'],
  'cat.international': ['Міжнародний ПЕП', 'International organisation PEP'],
  'cat.related': ['Пов’язана особа', 'Related person'],

  'act.created': ['Додано до реєстру', 'Added to registry'],
  'act.updated': ['Оновлено дані', 'Data updated'],
  'act.position_added': ['Додано посаду', 'Position added'],
  'act.position_removed': ['Прибрано посаду', 'Position removed'],
  'act.missing': ['Відсутній у джерелі', 'Missing from source'],
  'act.restored': ['Відновлено в джерелі', 'Restored in source'],
  'act.all': ['Усі дії', 'All events'],

  'field.pib': ['ПІБ', 'Full name'],
  'field.ipn': ['ІПН', 'Tax ID'],
  'field.dob': ['Дата народження', 'Date of birth'],
  'field.profile_url': ['Профіль', 'Profile'],
  'field.category': ['Категорія', 'Category'],
  'field.organization': ['Організація', 'Organization'],
  'field.country': ['Країна', 'Country'],
  'field.status': ['Статус', 'Status'],
  'field.position': ['Посада', 'Position'],
  'field.profile': ['Профіль', 'Profile'],

  'kind.person': ['Особа', 'Person'],
  'kind.company': ['Компанія', 'Company'],

  // ------------------------------------------------------------- dashboard
  'dash.sub': ['Стан реєстру ПЕП, останні зміни та джерела даних.', 'PEP registry state, latest changes and data sources.'],
  'dash.syncNow': ['Оновити зараз', 'Sync now'],
  'dash.openRegistry': ['Відкрити реєстр', 'Open registry'],
  'dash.addRelated': ['Додати пов’язану особу', 'Add related person'],
  'dash.statTotal': ['Усього записів', 'Total records'],
  'dash.statNew': ['Нових сьогодні', 'New today'],
  'dash.statUpdated': ['Оновлено сьогодні', 'Updated today'],
  'dash.statMissing': ['Відсутні в джерелах', 'Missing from sources'],
  'dash.statTotalSub': ['Остання синхронізація: {time}', 'Last sync: {time}'],
  'dash.statNewSub': ['Виявлено за поточну добу', 'Discovered today'],
  'dash.statUpdatedSub': ['Зміни або посади за добу', 'Changes or positions today'],
  'dash.statMissingSub': ['Збережені в реєстрі, не видалені', 'Kept in the registry, not deleted'],
  'dash.neverSynced': ['ще не було', 'never yet'],
  'dash.syncTitle': ['Синхронізація', 'Synchronisation'],
  'dash.lastSync': ['Остання синхронізація: {time}', 'Last sync: {time}'],
  'dash.nextSync': ['Наступне автооновлення: {time}', 'Next auto-update: {time}'],
  'dash.autoInterval': ['Кожні {n} год, поки відкрите вікно', 'Every {n} h while the window is open'],
  'dash.autoOff': ['Автооновлення вимкнено', 'Auto-update is off'],
  'dash.autoOffSub': ['Синхронізація запускається вручну або кнопкою «Оновити зараз».', 'Sync is started manually or with “Sync now”.'],
  'dash.autoOnLaunch': ['після запуску', 'after launch'],
  'dash.noSourcesTitle': ['Немає увімкнених джерел', 'No enabled sources'],
  'dash.noSourcesSub': ['Увімкніть вбудовані джерела або додайте власне, щоб синхронізувати реєстр.', 'Enable built-in sources or add a custom one to sync the registry.'],
  'dash.emptyTitle': ['Реєстр ПЕП порожній', 'PEP registry is empty'],
  'dash.emptyText': ['Синхронізуйте увімкнені джерела, щоб завантажити перелік публічних осіб. Дані зберігаються локально, а зміни фіксуються в журналі.', 'Sync enabled sources to load public officials. Data stays local and changes are recorded in the journal.'],
  'dash.emptyNoSources': ['Немає увімкнених джерел для синхронізації. Увімкніть джерела або створіть власне.', 'No enabled sources to sync. Enable sources or create a custom one.'],
  'dash.manageSources': ['Керувати джерелами', 'Manage sources'],
  'dash.recentChanges': ['Останні зміни', 'Recent changes'],
  'dash.recentChangesSub': ['Журнал змін реєстру', 'Registry change journal'],
  'dash.allChanges': ['Усі зміни', 'All changes'],
  'dash.noChanges': ['Змін ще немає. Запустіть синхронізацію джерел.', 'No changes yet. Start a source sync.'],
  'dash.recentRuns': ['Останні синхронізації', 'Recent sync runs'],
  'dash.allRuns': ['Уся історія', 'Full history'],
  'dash.noRuns': ['Синхронізацій ще не було.', 'No sync runs yet.'],
  'dash.sourcesTitle': ['Джерела даних', 'Data sources'],
  'dash.autoTitle': ['Автооновлення', 'Auto-update'],
  'dash.rowCount': ['рядків: {n}', 'rows: {n}'],

  // ------------------------------------------------------------- sync strip
  'sync.title': ['Синхронізація джерел', 'Syncing sources'],
  'sync.titleAuto': ['Автосинхронізація', 'Auto sync'],
  'sync.progress': ['{done} із {total} джерел', '{done} of {total} sources'],
  'sync.rows': ['рядків: {n}', 'rows: {n}'],
  'sync.counts': ['нових: {new} · оновлено: {updated} · без змін: {verified} · відсутні: {missing}', 'new: {new} · updated: {updated} · unchanged: {verified} · missing: {missing}'],
  'sync.current': ['Зараз: {name}', 'Now: {name}'],
  'sync.finished': ['Синхронізацію завершено', 'Sync finished'],
  'sync.finishedPartial': ['Синхронізацію завершено з помилками', 'Sync finished with errors'],
  'sync.failed': ['Помилка синхронізації', 'Sync failed'],
  'sync.runningShort': ['Оновлення…', 'Syncing…'],
  'sync.details': ['Деталі', 'Details'],
  'sync.hide': ['Сховати', 'Dismiss'],
  'sync.error': ['Помилка: {msg}', 'Error: {msg}'],
  'sync.wait': ['Очікування…', 'Waiting…'],
  'sync.sourceTitle': ['Синхронізувати джерело', 'Sync source'],
  'sync.toastDone': ['Синхронізацію завершено: нових {new}, оновлено {updated}, без змін {verified}, відсутніх {missing}', 'Sync complete: new {new}, updated {updated}, unchanged {verified}, missing {missing}'],
  'sync.toastPartial': ['Синхронізацію завершено з помилками: нових {new}, оновлено {updated}, відсутніх {missing}', 'Sync finished with errors: new {new}, updated {updated}, missing {missing}'],
  'sync.toastFailed': ['Помилка синхронізації: {msg}', 'Sync failed: {msg}'],

  // ------------------------------------------------------------- registry
  'reg.sub': ['Усі виявлені публічні особи та пов’язані записи. Натисніть на рядок, щоб відкрити картку.', 'All discovered public officials and related records. Click a row to open its card.'],
  'reg.syncUrl': ['Оновити з URL', 'Update from URL'],
  'reg.export': ['Експорт', 'Export'],
  'reg.sources': ['Джерела', 'Sources'],
  'reg.searchPh': ['Пошук за ПІБ, кодом, посадою, організацією, ІПН…', 'Search by name, code, position, organisation, tax ID…'],
  'reg.fCat': ['Категорія', 'Category'],
  'reg.fStatus': ['Статус', 'Status'],
  'reg.fSource': ['Джерело', 'Source'],
  'reg.allSources': ['Усі джерела', 'All sources'],
  'reg.fDate': ['Оновлення', 'Updated'],
  'reg.fDateAll': ['За весь час', 'Any time'],
  'reg.fDate24': ['За 24 години', 'Last 24 hours'],
  'reg.fDate7': ['За 7 днів', 'Last 7 days'],
  'reg.fDate30': ['За 30 днів', 'Last 30 days'],
  'reg.allCats': ['Усі категорії', 'All categories'],
  'reg.allStatuses': ['Усі статуси', 'All statuses'],
  'reg.reset': ['Скинути фільтри', 'Reset filters'],
  'reg.counterTotal': ['Усього записів', 'Total records'],
  'reg.counterNew': ['Нових сьогодні', 'New today'],
  'reg.counterUpdated': ['Оновлено сьогодні', 'Updated today'],
  'reg.colId': ['ID', 'ID'],
  'reg.colPib': ['ПІБ', 'Full name'],
  'reg.colCat': ['Категорія', 'Category'],
  'reg.colRelated': ['Пов’язана з', 'Related to'],
  'reg.colPos': ['Посада', 'Position'],
  'reg.colOrg': ['Організація', 'Organisation'],
  'reg.colCountry': ['Країна', 'Country'],
  'reg.colFirst': ['Дата виявлення', 'First seen'],
  'reg.colUpdated': ['Дата оновлення', 'Last updated'],
  'reg.colStatus': ['Статус', 'Status'],
  'reg.colSource': ['Джерело', 'Source'],
  'reg.showingAll': ['Показано {shown} із {total}', 'Showing {shown} of {total}'],
  'reg.range': ['Показано {from}–{to} із {total}', 'Showing {from}–{to} of {total}'],
  'reg.selectAllTitle': ['Вибрати всі записи за фільтром ({n})', 'Select all matching records ({n})'],
  'reg.noMatch': ['Немає записів за заданими фільтрами', 'No records match the filters'],
  'reg.noMatchSub': ['Змініть пошуковий запит або скиньте фільтри.', 'Change the search query or reset the filters.'],
  'reg.nothing': ['У реєстрі ще немає записів', 'No records in the registry yet'],
  'reg.nothingSub': ['Синхронізуйте джерела, щоб наповнити реєстр ПЕП.', 'Sync sources to populate the PEP registry.'],
  'reg.emptyNoSources': ['Немає увімкнених джерел. Увімкніть джерела в розділі «Джерела».', 'No enabled sources. Enable sources in “Sources”.'],
  'reg.selHint': ['Виберіть рядки, щоб експортувати чи скопіювати лише їх.', 'Select rows to export or copy only them.'],
  'reg.selected': ['Вибрано: {n}', 'Selected: {n}'],
  'reg.copySelected': ['Копіювати вибрані', 'Copy selected'],
  'reg.exportSelected': ['Експортувати вибрані', 'Export selected'],
  'reg.clearSel': ['Скасувати вибір', 'Clear selection'],
  'reg.syncStarted': ['Синхронізацію запущено', 'Sync started'],
  'reg.syncAlready': ['Синхронізація вже виконується', 'Sync is already running'],
  'reg.selectRow': ['Вибрати рядок', 'Select row'],
  'reg.selectAll': ['Вибрати всі відфільтровані рядки', 'Select all filtered rows'],
  'reg.lastSync': ['Остання синхронізація: {time}', 'Last sync: {time}'],

  // ------------------------------------------------------------- URL modal
  'url.title': ['Оновити з URL', 'Update from URL'],
  'url.sub': ['Вставте URL сторінки джерела. Якщо він збігається з джерелом — його буде синхронізовано. Інакше буде показано загальні метадані й запропоновано створити джерело.', 'Paste a source page URL. If it matches a source, the source is synced. Otherwise generic metadata is shown and you can create a source.'],
  'url.label': ['URL сторінки', 'Page URL'],
  'url.placeholder': ['https://…', 'https://…'],
  'url.check': ['Перевірити', 'Check'],
  'url.checking': ['Перевірка…', 'Checking…'],
  'url.matched': ['URL відповідає джерелу', 'URL matches a source'],
  'url.matchedMeta': ['Джерело: {name} ({id}) · збіг: {via}', 'Source: {name} ({id}) · match: {via}'],
  'url.syncSource': ['Синхронізувати джерело', 'Sync source'],
  'url.editSource': ['Редагувати джерело', 'Edit source'],
  'url.unmatched': ['Джерело не знайдено — загальні метадані', 'No matching source — generic metadata'],
  'url.unmatchedSub': ['Витягнуто заголовок, meta, Open Graph, JSON-LD, посилання тощо. Щоб додати структуроване джерело для реєстру, створіть його з цим URL.', 'Title, meta, Open Graph, JSON-LD, links and more were extracted. Create a source with this URL to parse it as a structured registry source.'],
  'url.createSource': ['Створити джерело', 'Create source'],
  'url.metaFields': ['Поле', 'Field'],
  'url.metaValue': ['Значення', 'Value'],
  'url.metaEmpty': ['Метаданих не знайдено.', 'No metadata found.'],
  'url.needUrl': ['Введіть URL сторінки', 'Enter a page URL'],
  'url.error': ['Не вдалося перевірити URL: {msg}', 'URL check failed: {msg}'],
  'url.via.url': ['за URL', 'URL pattern'],
  'url.via.domain': ['за доменом', 'domain'],
  'url.via.forced': ['вручну', 'manual'],
  'url.warnCount': ['Попереджень: {n}', 'Warnings: {n}'],

  // ------------------------------------------------------------- person card
  'person.title': ['Картка ПЕП', 'PEP card'],
  'person.close': ['Закрити', 'Close'],
  'person.addRelated': ['+ Пов’язана особа', '+ Related person'],
  'person.summary': ['Основні дані', 'Overview'],
  'person.category': ['Категорія', 'Category'],
  'person.position': ['Посада', 'Position'],
  'person.organization': ['Організація', 'Organisation'],
  'person.country': ['Країна', 'Country'],
  'person.ipn': ['ІПН (РНОКПП)', 'Tax ID (RNOKPP)'],
  'person.dob': ['Дата народження', 'Date of birth'],
  'person.source': ['Джерело', 'Source'],
  'person.profile': ['Профіль', 'Profile'],
  'person.openProfile': ['Відкрити профіль у браузері', 'Open profile in browser'],
  'person.firstSeen': ['Дата виявлення', 'First seen'],
  'person.lastUpdated': ['Дата оновлення', 'Last updated'],
  'person.lastChecked': ['Остання перевірка', 'Last checked'],
  'person.missingSince': ['Відсутній з', 'Missing since'],
  'person.positions': ['Посади', 'Positions'],
  'person.posActive': ['актуальна', 'active'],
  'person.posArchived': ['архівна', 'archived'],
  'person.posMeta': ['Вперше: {first} · востаннє: {last}', 'First seen: {first} · last seen: {last}'],
  'person.noPositions': ['Посади не вказані в джерелі.', 'No positions published by the source.'],
  'person.related': ['Пов’язані особи та компанії', 'Related persons & companies'],
  'person.relatedNone': ['Пов’язаних осіб не додано.', 'No related persons added.'],
  'person.relations': ['Пов’язана з', 'Related to'],
  'person.relationsNone': ['Пов’язаних осіб не вказано в джерелі.', 'No related persons published by the source.'],
  'person.openCard': ['Відкрити картку', 'Open card'],
  'person.changes': ['Журнал змін', 'Change journal'],
  'person.changesNone': ['Змін ще не було.', 'No changes yet.'],
  'person.showMore': ['Показати ще ({n})', 'Show more ({n})'],
  'person.checks': ['Історія перевірок', 'Check history'],
  'person.checksNone': ['Перевірок ще не було.', 'No checks yet.'],
  'person.missingBanner': ['Запис відсутній у джерелі з {time}. Дані збережено й не видалено.', 'Record has been missing from the source since {time}. Data is kept, not deleted.'],
  'person.notFound': ['Запис реєстру не знайдено.', 'Registry record not found.'],
  'person.loadError': ['Не вдалося завантажити картку: {msg}', 'Failed to load card: {msg}'],
  'person.sourceMissing': ['джерело відсутнє', 'source not found'],
  'person.chgField': ['Поле: {field}', 'Field: {field}'],
  'person.why': ['Чому в реєстрі', 'Why this record exists'],

  // ------------------------------------------------------- position info cards
  'pos.more': ['Детальніше', 'Read more'],
  'pos.less': ['Згорнути', 'Show less'],
  'pos.hint': ['Натисніть, щоб розгорнути деталі', 'Click to expand details'],
  'pos.sourceTitle': ['Назва посади в джерелі (НАЗК)', 'Position as published by the source (NACP)'],
  'pos.org': ['Організація', 'Institution'],
  'pos.code': ['Код організації в реєстрі НАЗК', 'Institution code in the NACP registry'],
  'pos.codeShort': ['ЄДРПОУ {code}', 'Code {code}'],
  'pos.period': ['Період', 'Period'],
  'pos.since': ['з {date}', 'since {date}'],
  'pos.until': ['до {date}', 'until {date}'],
  'pos.periodUnknown': ['період не вказано в джерелі', 'period not published by the source'],
  'pos.durYM': ['{y} р. {m} м.', '{y} y {m} m'],
  'pos.durY': ['{y} р.', '{y} y'],
  'pos.durM': ['{m} м.', '{m} m'],
  'pos.role': ['Що означає посада', 'What the position means'],
  'pos.inst': ['Про установу', 'About the institution'],
  'pos.registryDates': ['У реєстрі', 'In the registry'],

  // role glossary
  'role.boardHead': ['Очолює правління (колегіальний виконавчий орган) компанії, банку чи організації; відповідає за її поточну діяльність.', 'Heads the board (collective executive body) of a company, bank or organisation; responsible for its day-to-day operations.'],
  'role.head': ['Очолює колегіальний орган або установу (раду, комісію, службу, суд, комітет тощо).', 'Heads a collegial body or institution (council, commission, service, court, committee, etc.).'],
  'role.leader': ['Здійснює керівництво установою, підприємством чи організацією.', 'Manages an institution, enterprise or organisation.'],
  'role.director': ['Керівник підприємства, установи чи організації.', 'Director/head of an enterprise, institution or organisation.'],
  'role.deputy': ['Заступник керівника: виконує частину функцій керівника та заміщає його під час відсутності.', 'Deputy head: performs part of the head’s functions and acts in their absence.'],
  'role.member': ['Входить до складу колегіального органу (ради, комісії, правління, партії тощо) та бере участь у його рішеннях.', 'Member of a collegial body (council, commission, board, party, etc.) and takes part in its decisions.'],
  'role.judge': ['Здійснює правосуддя у відповідному суді.', 'Administers justice in the respective court.'],
  'role.prosecutor': ['Здійснює прокурорські повноваження: представництво інтересів держави, нагляд за додержанням законів, підтримання обвинувачення.', 'Exercises prosecutorial powers: representing the state, supervising legality, supporting prosecution.'],
  'role.minister': ['Член Кабінету Міністрів України, очолює міністерство та відповідає за державну політику у відповідній сфері.', 'Member of the Cabinet of Ministers, heads a ministry and is responsible for state policy in its area.'],
  'role.secretary': ['Керівна посада в органі чи установі (наприклад, державний секретар або секретар ради).', 'Senior post in a body or institution (e.g. state secretary or secretary of a council).'],
  'role.advisor': ['Надає консультації, готує пропозиції та аналітичні матеріали.', 'Provides advice, proposals and analytical materials.'],
  'role.assistant': ['Забезпечує діяльність керівника або депутата, готує матеріали та організовує зустрічі.', 'Supports a head or deputy: prepares materials and organises meetings.'],
  'role.authorized': ['Представляє державу або орган у визначеній сфері (уповноважений органу, представник).', 'Represents the state or a body in a defined area.'],
  'role.representative': ['Представляє інтереси держави, органу чи організації.', 'Represents the interests of the state, a body or an organisation.'],
  'role.manager': ['Керує підрозділом, напрямом роботи чи установою.', 'Manages a unit, area of work or institution.'],
  'role.president': ['Очолює установу, організацію чи компанію (президент).', 'Heads an institution, organisation or company.'],
  'role.mp': ['Народний депутат України — обраний представник, який здійснює законодавчу владу у Верховній Раді України.', 'People’s Deputy of Ukraine — elected representative exercising legislative power in the Verkhovna Rada.'],

  // institution dictionary
  'inst.nbu': ['Національний банк України — центральний банк держави: проводить грошово-кредитну політику, регулює банківський ринок і забезпечує стабільність гривні.', 'The National Bank of Ukraine is the central bank: it sets monetary policy, regulates the banking market and safeguards the hryvnia.'],
  'inst.vru': ['Верховна Рада України — єдиний законодавчий орган (парламент) України.', 'The Verkhovna Rada of Ukraine is the country’s sole legislative body (parliament).'],
  'inst.kmu': ['Кабінет Міністрів України — вищий орган виконавчої влади (уряд), відповідальний перед Президентом і Верховною Радою.', 'The Cabinet of Ministers of Ukraine is the highest executive body (government), accountable to the President and the Verkhovna Rada.'],
  'inst.opu': ['Офіс Президента України — постійно діючий допоміжний орган, що забезпечує діяльність Президента України.', 'The Office of the President of Ukraine is a standing support body that ensures the President’s activities.'],
  'inst.rnbo': ['Рада національної безпеки і оборони України — координаційний орган з питань національної безпеки й оборони при Президентові України.', 'The National Security and Defence Council of Ukraine is a coordination body on national security and defence under the President.'],
  'inst.nazk': ['Національне агентство з питань запобігання корупції (НАЗК) — центральний орган виконавчої влади, що формує та реалізує антикорупційну політику і веде реєстр ПЕП.', 'The National Agency on Corruption Prevention (NACP) is the central executive body that shapes and implements anti-corruption policy and maintains the PEP registry.'],
  'inst.sbu': ['Служба безпеки України — державний орган спеціального призначення, що забезпечує державну безпеку.', 'The Security Service of Ukraine is a special-purpose state body ensuring state security.'],
  'inst.nabu': ['Національне антикорупційне бюро України — правоохоронний орган, що розслідує корупційні правопорушення вищих посадовців.', 'The National Anti-Corruption Bureau of Ukraine is a law-enforcement body investigating corruption by senior officials.'],
  'inst.sap': ['Спеціалізована антикорупційна прокуратура — підрозділ Офісу Генерального прокурора, що здійснює нагляд за розслідуваннями НАБУ.', 'The Specialised Anti-Corruption Prosecutor’s Office is part of the Prosecutor General’s Office supervising NABU investigations.'],
  'inst.dbr': ['Державне бюро розслідувань — правоохоронний орган, що розслідує злочини правоохоронців, суддів та посадовців високого рівня.', 'The State Bureau of Investigation is a law-enforcement body investigating crimes by law enforcers, judges and senior officials.'],
  'inst.vrp': ['Вища рада правосуддя — колегіальний орган, що формує суддівський корпус і забезпечує незалежність суддів.', 'The High Council of Justice is a collegial body that forms the judiciary and safeguards judicial independence.'],
  'inst.vkks': ['Вища кваліфікаційна комісія суддів України — державний колегіальний орган, що оцінює кваліфікацію суддів і проводить конкурси на посади суддів.', 'The High Qualification Commission of Judges of Ukraine is a state collegial body that assesses judges and runs judicial competitions.'],
  'inst.ksu': ['Конституційний Суд України — єдиний орган конституційної юрисдикції, що вирішує питання відповідності законів Конституції.', 'The Constitutional Court of Ukraine is the sole body of constitutional jurisdiction deciding whether laws conform to the Constitution.'],
  'inst.supremeCourt': ['Верховний Суд — найвищий суд у системі судоустрою України.', 'The Supreme Court is the highest court in the Ukrainian judicial system.'],
  'inst.auditChamber': ['Рахункова палата — постійно діючий орган державного фінансового контролю (аудиту) від імені Верховної Ради України.', 'The Accounting Chamber is a standing state financial audit body acting on behalf of the Verkhovna Rada.'],
  'inst.police': ['Національна поліція України — центральний орган виконавчої влади, що забезпечує охорону прав і свобод людини та протидію злочинності.', 'The National Police of Ukraine is the central executive body protecting rights and freedoms and countering crime.'],
  'inst.agency': ['Державне агентство, служба чи інспекція — центральний орган виконавчої влади, що реалізує державну політику у визначеній сфері.', 'A state agency, service or inspectorate is a central executive body implementing state policy in a specific area.'],
  'inst.ministry': ['Міністерство — центральний орган виконавчої влади, що забезпечує формування та реалізацію державної політики у відповідній сфері; очолюється міністром.', 'A ministry is a central executive body that shapes and implements state policy in its area; it is headed by a minister.'],
  'inst.court': ['Суд — орган судової влади, що здійснює правосуддя відповідно до закону.', 'A court is a judicial body that administers justice in accordance with the law.'],
  'inst.prosecution': ['Прокуратура — система органів, що здійснюють прокурорські повноваження (представництво інтересів держави, нагляд, обвинувачення).', 'The prosecution service exercises prosecutorial powers: representing the state, supervision and accusation.'],
  'inst.party': ['Політична партія — добровільне об’єднання громадян, що бере участь у формуванні та здійсненні державної влади.', 'A political party is a voluntary association of citizens participating in shaping and exercising state power.'],
  'inst.localGov': ['Місцевий орган влади (державна адміністрація, обласна чи міська рада) — орган, що реалізує повноваження на відповідній території.', 'A local authority (state administration, regional or city council) exercises powers in the relevant territory.'],
  'inst.ngo': ['Громадська організація — добровільне об’єднання громадян для захисту спільних інтересів.', 'A civil society organisation is a voluntary association of citizens protecting common interests.'],
  'inst.charity': ['Благодійна організація — установа, що здійснює благодійну діяльність за рахунок власних та залучених коштів.', 'A charitable organisation carries out charitable activities using its own and raised funds.'],
  'inst.jsc': ['Акціонерне товариство — господарське товариство, статутний капітал якого поділений на акції.', 'A joint-stock company is a business company whose share capital is divided into shares.'],
  'inst.llc': ['Товариство з обмеженою відповідальністю — господарське товариство з поділом статутного капіталу на частки учасників.', 'A limited liability company is a business company whose capital is divided into participants’ shares.'],
  'inst.stateEnt': ['Державне підприємство — підприємство, засноване на державній власності, що діє для виконання суспільно значущих функцій.', 'A state enterprise is publicly owned and operates to perform functions of public importance.'],
  'inst.university': ['Університет — заклад вищої освіти, що провадить освітню та наукову діяльність.', 'A university is a higher education institution conducting education and research.'],
  'inst.academy': ['Академія або інститут — наукова чи освітня установа.', 'An academy or institute is a research or educational institution.'],

  // why this record exists: categories, NACP person kinds and register sections
  'ctx.cat.national': ['Національний публічний діяч — особа, яка виконує публічні функції в Україні (Президент, депутати, міністри, судді, керівники держорганів тощо).', 'National public official — a person performing public functions in Ukraine (President, MPs, ministers, judges, heads of state bodies, etc.).'],
  'ctx.cat.foreign': ['Іноземний публічний діяч — особа, яка обіймає публічну посаду в іноземній державі.', 'Foreign public official — a person holding a public office in a foreign state.'],
  'ctx.cat.international': ['Міжнародний публічний діяч — особа, яка обіймає керівну посаду в міжнародній організації.', 'International public official — a person holding a senior post in an international organisation.'],
  'ctx.cat.related': ['Пов’язана особа — член сім’ї або особа, пов’язана з публічним діячем (партнер, представник, керівник чи бенефіціар компанії тощо).', 'Related person — a family member or a person connected with a public official (partner, representative, company head or beneficiary, etc.).'],
  'ctx.kindLabel': ['Тип особи в реєстрі НАЗК', 'Person type in the NACP registry'],
  'ctx.kind.Public': ['Публічний діяч', 'Public official'],
  'ctx.kind.Family': ['Член сім’ї публічного діяча', 'Family member of a public official'],
  'ctx.kind.Related': ['Пов’язана особа', 'Related person'],
  'ctx.kind.LostPublic': ['Особа, що втратила статус політично значущої особи', 'Person who lost the status of a politically exposed person'],
  'ctx.kind.LostRelated': ['Особа, що втратила статус близької чи пов’язаної особи', 'Person who lost the status of a close or related person'],
  'ctx.sectionLabel': ['Розділ реєстру НАЗК', 'NACP registry section'],
  'ctx.section.0': ['Розділ не визначено', 'Section not specified'],
  'ctx.section.2': ['Іноземні публічні діячі', 'Foreign public officials'],
  'ctx.section.5': ['Діячі, що виконують публічні функції в міжнародних організаціях', 'Persons performing public functions in international organisations'],
  'ctx.section.6': ['Члени сім’ї національних публічних діячів', 'Family members of national public officials'],
  'ctx.section.7': ['Члени сім’ї іноземних публічних діячів', 'Family members of foreign public officials'],
  'ctx.section.8': ['Члени сім’ї діячів, які виконують публічні функції в міжнародних організаціях', 'Family members of persons performing public functions in international organisations'],
  'ctx.section.9': ['Особи, пов’язані з національними публічними діячами', 'Persons related to national public officials'],
  'ctx.section.10': ['Особи, пов’язані з іноземними публічними діячами', 'Persons related to foreign public officials'],
  'ctx.section.12': ['Особи, кінцевими бенефіціарними власниками яких є національні публічні діячі', 'Entities whose ultimate beneficial owners are national public officials'],
  'ctx.section.14': ['Особи, кінцевими бенефіціарними власниками яких є діячі міжнародних організацій', 'Entities whose ultimate beneficial owners are officials of international organisations'],
  'ctx.section.15': ['Особи, кінцевими бенефіціарними власниками яких є члени сім’ї національних публічних діячів та пов’язані з ними особи', 'Entities whose ultimate beneficial owners are family members or related persons of national public officials'],
  'ctx.section.18': ['Національні публічні діячі, які станом на звітну дату виконують публічні функції', 'National public officials who perform public functions as of the reporting date'],
  'ctx.section.19': ['Національні публічні діячі, які припинили виконання публічних функцій не більше року тому', 'National public officials who ceased performing public functions within the last year'],
  'ctx.section.20': ['Національні публічні діячі, які припинили виконання публічних функцій понад рік тому', 'National public officials who ceased performing public functions more than a year ago'],
  'ctx.section.99': ['Інші', 'Other'],
  'ctx.sectionOther': ['Розділ {n}', 'Section {n}'],

  // ------------------------------------------------------------- history
  'hist.sub': ['Запуски синхронізації та журнал змін реєстру.', 'Sync runs and the registry change journal.'],
  'hist.tabRuns': ['Синхронізації', 'Sync runs'],
  'hist.tabChanges': ['Журнал змін', 'Change journal'],
  'hist.colRun': ['Запуск', 'Run'],
  'hist.colStarted': ['Початок', 'Started'],
  'hist.colDuration': ['Тривалість', 'Duration'],
  'hist.colTrigger': ['Тригер', 'Trigger'],
  'hist.colStatus': ['Статус', 'Status'],
  'hist.colSources': ['Джерела', 'Sources'],
  'hist.colRows': ['Рядків', 'Rows'],
  'hist.colCounts': ['Нові / Оновлені / Без змін / Відсутні', 'New / Updated / Unchanged / Missing'],
  'hist.colChanges': ['Змін', 'Changes'],
  'hist.colError': ['Помилка', 'Error'],
  'hist.noRuns': ['Синхронізацій ще не було.', 'No sync runs yet.'],
  'hist.noChanges': ['Змін ще не було.', 'No changes yet.'],
  'hist.noChangesFiltered': ['Немає подій за заданими фільтрами.', 'No events match the filters.'],
  'hist.allActions': ['Усі дії', 'All events'],
  'hist.searchPh': ['Пошук у журналі: ПІБ, код, значення…', 'Search journal: name, code, value…'],
  'hist.colWhen': ['Коли', 'When'],
  'hist.colPerson': ['Особа', 'Person'],
  'hist.colAction': ['Дія', 'Action'],
  'hist.colField': ['Поле', 'Field'],
  'hist.colOld': ['Було', 'Before'],
  'hist.colNew': ['Стало', 'After'],
  'hist.colSource': ['Джерело', 'Source'],
  'hist.pageOf': ['Сторінка {page} із {pages}', 'Page {page} of {pages}'],
  'hist.range': ['{from}–{to} із {total}', '{from}–{to} of {total}'],
  'hist.prev': ['← Назад', '← Prev'],
  'hist.next': ['Далі →', 'Next →'],
  'hist.journalTotal': ['Усього подій: {n}', 'Total entries: {n}'],
  'hist.runTitle': ['Запуск синхронізації #{id}', 'Sync run #{id}'],
  'hist.runStarted': ['Початок', 'Started'],
  'hist.runFinished': ['Завершення', 'Finished'],
  'hist.runDuration': ['Тривалість', 'Duration'],
  'hist.runTrigger': ['Тригер', 'Trigger'],
  'hist.runStatus': ['Статус', 'Status'],
  'hist.runTotals': ['Підсумки', 'Totals'],
  'hist.runSourcesTotal': ['{ok} з {total} успішно', '{ok} of {total} succeeded'],
  'hist.runPerSource': ['Джерела запуску', 'Run sources'],
  'hist.runPositions': ['Посад додано / прибрано: {added} / {removed}', 'Positions added / removed: {added} / {removed}'],
  'hist.runError': ['Помилка запуску', 'Run error'],
  'hist.runNotFound': ['Запуск синхронізації не знайдено.', 'Sync run not found.'],
  'hist.runLoadError': ['Не вдалося завантажити запуск: {msg}', 'Failed to load run: {msg}'],
  'hist.noSources': ['Джерел не зафіксовано.', 'No sources recorded.'],
  'hist.sec': ['{n} с', '{n} s'],
  'hist.minSec': ['{m} хв {s} с', '{m} min {s} s'],
  'hist.pages': ['{n} стор.', '{n} p.'],
  'hist.openPerson': ['Відкрити картку ПЕП', 'Open PEP card'],
  'hist.colTotals': ['Нові', 'New'],
  'hist.colUpd': ['Оновлені', 'Updated'],
  'hist.colVer': ['Без змін', 'Unchanged'],
  'hist.colMis': ['Відсутні', 'Missing'],

  // ------------------------------------------------------------- related
  'rel.sub': ['Ручний довідник пов’язаних осіб і компаній із прив’язкою до записів ПЕП.', 'Manual directory of related persons and companies linked to PEP records.'],
  'rel.add': ['+ Додати запис', '+ Add entry'],
  'rel.searchPh': ['Пошук за ім’ям, зв’язком, приміткою…', 'Search by name, relation, note…'],
  'rel.allKinds': ['Усі типи', 'All types'],
  'rel.colId': ['ID', 'ID'],
  'rel.colKind': ['Тип', 'Type'],
  'rel.colName': ['Ім’я / назва', 'Name'],
  'rel.colRelation': ['Зв’язок', 'Relation'],
  'rel.colPep': ['Пов’язаний ПЕП', 'Linked PEP'],
  'rel.colNote': ['Примітка', 'Note'],
  'rel.colUpdated': ['Оновлено', 'Updated'],
  'rel.colActions': ['Дії', 'Actions'],
  'rel.empty': ['Записів ще немає', 'No entries yet'],
  'rel.emptySub': ['Додайте пов’язаних осіб чи компанії вручну й за потреби прив’яжіть їх до запису ПЕП.', 'Add related persons or companies manually and link them to a PEP record when needed.'],
  'rel.noMatch': ['Немає записів за фільтрами.', 'No entries match the filters.'],
  'rel.editTitle': ['Редагувати пов’язаний запис', 'Edit related entry'],
  'rel.newTitle': ['Новий пов’язаний запис', 'New related entry'],
  'rel.kind': ['Тип запису', 'Entry type'],
  'rel.name': ['ПІБ або назва', 'Full name or company name'],
  'rel.namePh': ['напр., Іваненко Іван Іванович або ТОВ «Приклад»', 'e.g. Ivan Ivanenko or Example LLC'],
  'rel.relation': ['Тип зв’язку', 'Relation'],
  'rel.relationPh': ['напр., дружина, син, бенефіціар…', 'e.g. spouse, son, beneficiary…'],
  'rel.pep': ['Пов’язаний ПЕП', 'Linked PEP'],
  'rel.pepNone': ['Не прив’язувати', 'Not linked'],
  'rel.pepSearchPh': ['Пошук ПЕП…', 'Find PEP…'],
  'rel.note': ['Примітка', 'Note'],
  'rel.notePh': ['Довільна примітка…', 'Optional note…'],
  'rel.sourceUrl': ['Посилання на джерело', 'Source URL'],
  'rel.sourceUrlPh': ['https://…', 'https://…'],
  'rel.save': ['Зберегти', 'Save'],
  'rel.saved': ['Запис збережено', 'Entry saved'],
  'rel.deleted': ['Запис видалено', 'Entry deleted'],
  'rel.deleteConfirm': ['Видалити запис «{name}»?', 'Delete entry “{name}”?'],
  'rel.nameRequired': ['Вкажіть ім’я або назву', 'Enter a name'],
  'rel.count': ['Записів: {n}', 'Entries: {n}'],
  'rel.sourceLinkTitle': ['Відкрити посилання на джерело', 'Open source link'],

  // ------------------------------------------------------------- settings
  'set.sub': ['Автооновлення, вигляд, експорт, джерела даних і резервні копії.', 'Auto-update, appearance, export, data sources and backups.'],
  'set.autoTitle': ['Автооновлення реєстру', 'Registry auto-update'],
  'set.autoHint': ['Працює лише поки відкрите вікно застосунку. Після запуску застарілий реєстр оновлюється автоматично.', 'Works only while the application window is open. On launch a stale registry is refreshed automatically.'],
  'set.autoToggle': ['Автоматично оновлювати реєстр', 'Automatically refresh the registry'],
  'set.autoInterval': ['Інтервал, годин (1–168)', 'Interval, hours (1–168)'],
  'set.autoInvalid': ['Інтервал має бути цілим числом від 1 до 168', 'Interval must be a whole number from 1 to 168'],
  'set.autoSaved': ['Автооновлення збережено', 'Auto-update saved'],
  'set.off': ['вимкнено', 'off'],
  'set.syncNever': ['ще не було', 'never yet'],
  'set.sourcesTitle': ['Джерела даних', 'Data sources'],
  'set.sourcesHint': ['Вбудовані й власні джерела, їхні URL, шаблони збігу та блок [registry].', 'Built-in and custom sources, their URLs, match patterns and [registry] block.'],
  'set.manageSources': ['Керувати джерелами', 'Manage sources'],
  'set.addSource': ['+ Додати джерело', '+ Add source'],
  'set.enabled': ['увімкнено', 'enabled'],
  'set.disabled': ['вимкнено', 'disabled'],
  'set.sourcesNone': ['Джерел не знайдено.', 'No sources found.'],
  'set.sourcesStats': ['увімкнено: {on} із {total}', 'enabled: {on} of {total}'],
  'set.appearanceTitle': ['Вигляд і мова', 'Appearance & language'],
  'set.lang': ['Мова інтерфейсу', 'Interface language'],
  'set.theme': ['Тема', 'Theme'],
  'set.themeSystem': ['Системна', 'System'],
  'set.themeLight': ['Світла', 'Light'],
  'set.themeDark': ['Темна', 'Dark'],
  'set.exportTitle': ['Експорт', 'Export'],
  'set.defaultFormat': ['Типовий формат файлу', 'Default file format'],
  'set.csvSep': ['Роздільник CSV', 'CSV separator'],
  'set.exportHint': ['Ці параметри використовуються у вікні експорту реєстру.', 'Used by the registry export window.'],
  'set.exportSaved': ['Параметри експорту збережено', 'Export settings saved'],
  'set.dataTitle': ['Дані та резервні копії', 'Data & backups'],
  'set.dataDir': ['Тека даних', 'Data folder'],
  'set.portable': ['Портативний режим', 'Portable mode'],
  'set.yes': ['так', 'yes'],
  'set.no': ['ні', 'no'],
  'set.dbSize': ['Розмір даних', 'Data size'],
  'set.dbEntries': ['Записів у реєстрі', 'Registry records'],
  'set.cacheStats': ['сторінок: {n} · {size}', '{n} pages · {size}'],
  'set.clearCache': ['Очистити кеш', 'Clear cache'],
  'set.cacheCleared': ['Кеш очищено', 'Cache cleared'],
  'set.openExports': ['Відкрити теку експортів', 'Open exports folder'],
  'set.backupsTitle': ['Резервні копії', 'Backups'],
  'set.backupsHint': ['Копія створюється після кожної синхронізації; зберігаються останні 10.', 'A backup is made after every sync; the latest 10 are kept.'],
  'set.createBackup': ['Створити копію', 'Create backup'],
  'set.backupCreated': ['Копію створено: {name}', 'Backup created: {name}'],
  'set.backupsNone': ['Резервних копій ще немає.', 'No backups yet.'],
  'set.backupDir': ['Тека копій', 'Backups folder'],
  'set.backupAt': ['створено: {time}', 'created: {time}'],
  'set.helpTitle': ['Довідка', 'Help'],
  'set.helpHint': ['Як працює реєстр, формат джерел TOML, експорт і доброчесність.', 'How the registry works, TOML source format, export and integrity.'],
  'set.openHelp': ['Відкрити довідку', 'Open help'],

  // ------------------------------------------------------------- export
  'export.title': ['Експорт реєстру', 'Export registry'],
  'export.close': ['Закрити', 'Close'],
  'export.scopeLabel': ['Що експортувати', 'What to export'],
  'export.scopeAll': ['Усі відфільтровані записи', 'All filtered records'],
  'export.scopeSelected': ['Лише вибрані ({n})', 'Selected only ({n})'],
  'export.rowsNote': ['Буде експортовано: {rows} рядків × {cols} колонок', 'To export: {rows} rows × {cols} columns'],
  'export.nothing': ['Немає записів для експорту (перевірте фільтр або вибір).', 'No records to export (check the filter or selection).'],
  'export.copyEmpty': ['Немає записів для копіювання (перевірте фільтр або вибір).', 'No records to copy (check the filter or selection).'],
  'export.exporting': ['Експортування…', 'Exporting…'],
  'export.completeTitle': ['Експорт завершено', 'Export complete'],
  'export.download': ['Завантажити', 'Download'],
  'export.reveal': ['Показати в теці', 'Show in folder'],
  'export.again': ['Ще експорт', 'Export more'],
  'export.recent': ['Останні експорти', 'Recent exports'],
  'export.recentEmpty': ['Експортів ще немає.', 'No exports yet.'],
  'export.openFolder': ['Відкрити теку експортів', 'Open exports folder'],
  'export.copied': ['Скопійовано: {n} рядків', 'Copied: {n} rows'],
  'export.failed': ['Помилка експорту', 'Export failed'],
  'export.rowsLabel': ['рядків: {n}', 'rows: {n}'],
  'export.colsLabel': ['колонок: {n}', 'columns: {n}'],
  'export.selectedShort': ['вибрані: {n}', 'selected: {n}'],
  'export.fileTitle': ['Файл', 'File'],
  'export.clipTitle': ['Скопіювати в буфер обміну', 'Copy to clipboard'],
  'export.sep': ['Роздільник CSV:', 'CSV separator:'],
  'export.sepSemicolon': ['; — Excel (укр. локаль)', '; — Excel (Ukrainian locale)'],
  'export.sepComma': [', — стандарт', ', — standard'],
  'export.sepTab': ['Табуляція', 'Tab'],
  'export.sepPipe': ['| — вертикальна риска', '| — pipe'],
  'export.fmtXlsxHint': ['Excel-таблиця', 'Excel workbook'],
  'export.fmtCsvHint': ['Таблиця з роздільником', 'Delimited table'],
  'export.fmtJsonHint': ['Масив об’єктів', 'Array of objects'],
  'export.fmtTxtHint': ['Текст із відступами', 'Aligned plain text'],
  'export.fmtXmlHint': ['Табличний XML', 'Tabular XML'],
  'export.fmtDefault': ['типово', 'default'],
  'export.clip.plain': ['Текст', 'Plain text'],
  'export.clip.tsv': ['TSV (Excel)', 'TSV (Excel)'],
  'export.clip.md': ['Markdown', 'Markdown'],
  'export.clip.html': ['HTML (Word)', 'HTML (Word)'],
  'export.print': ['Друк / PDF', 'Print / PDF'],
  'export.printHint': ['Відкриє системний діалог друку — можна зберегти як PDF', 'Opens the system print dialog — you can save as PDF'],
  'export.printTitle': ['Реєстр ПЕП', 'PEP Registry'],
  'export.printMeta': ['Рядків: {rows} · Колонок: {cols} · {time}', 'Rows: {rows} · Columns: {cols} · {time}'],

  // ------------------------------------------------------------- updates / about
  'update.banner': ['Доступна нова версія AvgD {latest} (у вас {current})', 'AvgD {latest} is available (you have {current})'],
  'update.update': ['Оновити', 'Update'],
  'update.later': ['Пізніше', 'Later'],
  'update.title': ['Оновлення AvgD', 'AvgD update'],
  'update.close': ['Закрити', 'Close'],
  'update.current': ['Встановлена версія', 'Installed version'],
  'update.latest': ['Доступна версія', 'Available version'],
  'update.notes': ['Що нового', 'What’s new'],
  'update.noNotes': ['Опис змін не вказано.', 'No release notes provided.'],
  'update.asset': ['Файл оновлення', 'Update file'],
  'update.installMode': ['Спосіб встановлення', 'Install mode'],
  'update.mode.inno': ['Установщик (setup.exe)', 'Installer (setup.exe)'],
  'update.mode.msi': ['MSI-пакет', 'MSI package'],
  'update.mode.portable': ['Портативна версія', 'Portable build'],
  'update.download': ['Завантажити оновлення', 'Download update'],
  'update.downloading': ['Завантаження оновлення… {pct}%', 'Downloading update… {pct}%'],
  'update.downloaded': ['Оновлення завантажено й перевірено (SHA-256).', 'The update has been downloaded and verified (SHA-256).'],
  'update.apply': ['Перезапустити й оновити зараз', 'Restart and update now'],
  'update.applyNote': ['AvgD закриється, встановить оновлення та перезапуститься. Ваші дані реєстру не зміняться.', 'AvgD will close, install the update and restart. Your registry data will not be changed.'],
  'update.applying': ['Оновлення встановлюється… AvgD перезапуститься автоматично.', 'Installing the update… AvgD will restart automatically.'],
  'update.releasePage': ['Сторінка релізу', 'Release page'],
  'update.checking': ['Перевірка оновлень…', 'Checking for updates…'],
  'update.uptodate': ['У вас остання версія AvgD.', 'You have the latest version of AvgD.'],
  'update.availableToast': ['Доступна нова версія AvgD {v}', 'AvgD {v} is available'],
  'update.checkError': ['Не вдалося перевірити оновлення: {msg}', 'Could not check for updates: {msg}'],
  'update.downloadError': ['Не вдалося завантажити оновлення: {msg}', 'Could not download the update: {msg}'],
  'update.applyError': ['Не вдалося запустити оновлення: {msg}', 'Could not start the update: {msg}'],
  'update.lastChecked': ['Остання перевірка: {time}', 'Last checked: {time}'],
  'set.aboutTitle': ['О програмі та діагностика', 'About & diagnostics'],
  'set.aboutVersion': ['Версія', 'Version'],
  'set.aboutDataDir': ['Тека даних', 'Data folder'],
  'set.aboutDb': ['База реєстру', 'Registry database'],
  'set.aboutSchema': ['Версія схеми', 'Schema version'],
  'set.aboutInstallMode': ['Спосіб встановлення', 'Install mode'],
  'set.aboutSeed': ['Вбудований знімок НАЗК', 'Bundled NACP snapshot'],
  'set.aboutSeedYes': ['доступний', 'available'],
  'set.aboutSeedNo': ['відсутній', 'not available'],
  'set.aboutSeedApplied': ['застосовано {time}', 'applied {time}'],
  'set.aboutLastBackup': ['Остання резервна копія', 'Latest backup'],
  'set.aboutNone': ['немає', 'none'],
  'set.aboutLogs': ['Журнал', 'Log file'],
  'set.aboutAutoCheck': ['Перевіряти оновлення автоматично (GitHub Releases)', 'Check for updates automatically (GitHub Releases)'],
  'set.aboutCheckNow': ['Перевірити оновлення', 'Check for updates'],
  'set.aboutOpenData': ['Відкрити папку даних', 'Open data folder'],
  'set.aboutOpenLogs': ['Відкрити логи', 'Open logs'],
  'set.aboutCopyDiag': ['Скопіювати діагностику', 'Copy diagnostics'],
  'set.aboutDiagCopied': ['Діагностику скопійовано в буфер', 'Diagnostics copied to clipboard'],
  'set.aboutUpdateStatus': ['Оновлення', 'Updates'],
  'set.aboutPrivacy': ['Застосунок працює локально. Єдиний додатковий мережевий запит — перевірка оновлень на GitHub (можна вимкнути).', 'The app runs locally. The only additional network request is the GitHub update check (can be disabled).'],
  'reg.loadSeed': ['Завантажити вбудований знімок НАЗК (02.2025)', 'Load bundled NACP snapshot (02.2025)'],
  'reg.loadSeedBusy': ['Завантаження знімка…', 'Loading snapshot…'],
  'reg.loadSeedDone': ['Вбудований знімок завантажено: {n} записів', 'Bundled snapshot loaded: {n} records'],
  'reg.nothingSubSeed': ['Завантажте вбудований знімок НАЗК (65 688 осіб) одним кліком, імпортуйте власний XML або синхронізуйте джерела.', 'Load the bundled NACP snapshot (65,688 persons) with one click, import your own XML or sync sources.'],
  'reg.seedBadge': ['вбудований знімок 02.2025', 'bundled snapshot 02.2025'],

  // ------------------------------------------------------------- toasts / errors
  'toast.copyFailed': ['Не вдалося скопіювати', 'Copy failed'],
  'err.offline': ['Немає зв’язку з локальним сервером. Перевірте, чи він запущений.', 'Cannot reach the local server. Check that it is running.'],
  'err.badJson': ['Сервер повернув некоректну відповідь.', 'The server returned an invalid response.'],
  'err.unknown': ['Невідома помилка', 'Unknown error'],
  'err.siteNetwork': ['Не вдалося підключитися до сайту.', 'Could not connect to the site.'],
  'err.timeout': ['Сайт не відповів вчасно (тайм-аут).', 'The site did not respond in time (timeout).'],
  'err.robots': ['Завантаження заборонено robots.txt цього сайту.', 'Fetching is disallowed by this site’s robots.txt.'],
  'err.sourceNotFound': ['Джерело не знайдено.', 'Source not found.'],
  'err.invalidUrl': ['Введене значення не схоже на URL сторінки', 'The value does not look like a page URL'],

  // ------------------------------------------------------------- sources / editor (shared)
  'sources.title': ['Джерела даних', 'Data sources'],
  'sources.new': ['Нове джерело', 'New source'],
  'sources.searchPlaceholder': ['Пошук за назвою, id, описом…', 'Search by name, id, description…'],
  'sources.empty': ['Нічого не знайдено', 'Nothing found'],
  'sources.enabled': ['Увімкнено', 'Enabled'],
  'sources.disabled': ['вимкнено', 'disabled'],
  'sources.builtin': ['вбудоване', 'built-in'],
  'sources.custom': ['власне', 'custom'],
  'sources.override': ['змінене вбудоване', 'modified built-in'],
  'sources.fields': ['полів: {n}', 'fields: {n}'],
  'sources.edit': ['Редагувати', 'Edit'],
  'sources.duplicate': ['Дублювати', 'Duplicate'],
  'sources.delete': ['Видалити', 'Delete'],
  'sources.reset': ['Скинути', 'Reset'],
  'sources.deleteConfirm': ['Видалити власне джерело «{name}»? Файл буде вилучено з теки даних.', 'Delete custom source “{name}”? Its file will be removed from the data folder.'],
  'sources.resetConfirm': ['Скинути зміни й повернути вбудовану версію джерела «{name}»?', 'Discard changes and restore the built-in version of “{name}”?'],
  'sources.deleteBuiltinHint': ['Вбудоване джерело не можна видалити — його можна лише вимкнути', 'A built-in source cannot be deleted — only disabled'],
  'sources.deleted': ['Джерело видалено', 'Source deleted'],
  'sources.resetDone': ['Повернуто вбудовану версію', 'Built-in version restored'],
  'sources.duplicated': ['Створено копію: {id}', 'Copy created: {id}'],
  'sources.saved': ['Джерело збережено', 'Source saved'],
  'sources.toggled': ['Джерело оновлено', 'Source updated'],
  'sources.loadError': ['Не вдалося завантажити джерела: {msg}', 'Failed to load sources: {msg}'],

  // ------------------------------------------------------------- offline XML snapshot
  'snap.badge': ['знімок XML', 'XML snapshot'],
  'snap.records': ['записів: {n}', 'records: {n}'],
  'snap.lastImport': ['останній імпорт: {time}', 'last import: {time}'],
  'snap.neverImported': ['ще не імпортовано', 'not imported yet'],
  'snap.importBtn': ['Імпортувати XML…', 'Import XML…'],
  'snap.replaceBtn': ['Замінити файл…', 'Replace file…'],
  'snap.importing': ['Імпортування…', 'Importing…'],
  'snap.busyHint': ['Файл обробляється локально. Не закривайте застосунок до завершення імпорту.', 'The file is being processed locally. Keep the application open until the import finishes.'],
  'snap.hint': ['Оберіть XML-файл вивантаження з реєстру НАЗК (ShortPEP). Поточні записи знімка оновлюються: нові особи додаються, наявні звіряються за id НАЗК.', 'Choose an XML export of the NACP PEP registry (ShortPEP). Snapshot records are updated in place: new persons are added, existing ones are matched by their NACP id.'],
  'snap.notXml': ['Оберіть XML-файл знімка НАЗК', 'Choose an XML snapshot file'],
  'snap.replaceConfirm': ['Імпортувати новий знімок НАЗК із файлу «{name}»? Поточні записи знімка буде оновлено, а відсутні в файлі — позначено відсутніми.', 'Import a new NACP snapshot from “{name}”? Existing snapshot records will be updated and those absent from the file will be marked missing.'],
  'snap.imported': ['Знімок імпортовано: записів {rows}, нових {new}, оновлених {updated}, без змін {verified}, відсутніх {missing} · {sec} с', 'Snapshot imported: records {rows}, new {new}, updated {updated}, verified {verified}, missing {missing} · {sec} s'],
  'snap.importFailed': ['Не вдалося імпортувати знімок: {msg}', 'Snapshot import failed: {msg}'],

  'editor.back': ['← До списку джерел', '← Back to sources'],
  'editor.newTitle': ['Нове джерело', 'New source'],
  'editor.editTitle': ['Редагування: {id}', 'Editing: {id}'],
  'editor.tomlLabel': ['Опис джерела (TOML)', 'Source definition (TOML)'],
  'editor.test': ['Перевірити', 'Test'],
  'editor.testing': ['Перевірка…', 'Testing…'],
  'editor.save': ['Зберегти', 'Save'],
  'editor.saving': ['Збереження…', 'Saving…'],
  'editor.cancel': ['Скасувати', 'Cancel'],
  'editor.format': ['Форматувати', 'Format'],
  'editor.testUrl': ['URL або запит для перевірки (порожньо — url джерела)', 'URL or query to test (empty — source url)'],
  'editor.refresh': ['Оновити (не з кешу)', 'Refresh (bypass cache)'],
  'editor.testTitle': ['Результат перевірки', 'Test result'],
  'editor.testRows': ['Рядків: {rows} · сторінок: {pages} · {ms} мс', 'Rows: {rows} · pages: {pages} · {ms} ms'],
  'editor.testFromCache': ['з кешу', 'from cache'],
  'editor.testLive': ['живе завантаження', 'live fetch'],
  'editor.fieldCounts': ['Заповненість полів', 'Field fill'],
  'editor.preview': ['Перші {n} рядків', 'First {n} rows'],
  'editor.noRows': ['Рядків немає — перевірте селектори.', 'No rows — check the selectors.'],
  'editor.testedAt': ['Перевірено: {time}', 'Tested: {time}'],
  'editor.newTemplateHint': ['Опишіть структуру сторінки в TOML. Якщо джерело не публікує поле (напр., ІПН чи дату народження), лиште селектор порожнім — колонка буде порожньою, без вигадування.', 'Describe the page structure in TOML. If the source does not publish a field (e.g. tax ID or date of birth), leave its selector empty — the column stays empty, nothing is guessed.'],
  'editor.registryHint': ['Блок [registry] (необов’язковий) задає категорію ПЕП (national, foreign, international, related), організацію та країну для картки в реєстрі. Без нього організацією стане назва джерела.', 'The optional [registry] block sets the PEP category (national, foreign, international, related), organisation and country for the registry card. Without it the organisation defaults to the source name.'],
  'editor.overridesNote': ['Це вбудоване джерело. Збереження створить власну копію в теці даних, яка перекриє вбудовану.', 'This is a built-in source. Saving creates a custom copy in the data folder that overrides the built-in one.'],
  'editor.newExists': ['Джерело з id «{id}» вже існує. Перезаписати його?', 'A source with id “{id}” already exists. Overwrite it?'],
  'editor.builtinReset': ['Скинути до вбудованого', 'Reset to built-in'],
  'editor.docsHint': ['Підказка: «a @href» — атрибут елемента; «+ p» — наступний елемент-сусід рядка; «~ p» — будь-який наступний сусід. Трансформації: trim, collapse_ws, abs_url, digits_only, lower, upper, date_iso:<формат>, regex_replace:<шаблон>:<заміна>. Поля для реєстру: pib, ipn, dob, position, profile.', 'Hint: “a @href” reads an attribute; “+ p” is the next element sibling of the row; “~ p” is any following sibling. Transforms: trim, collapse_ws, abs_url, digits_only, lower, upper, date_iso:<format>, regex_replace:<pattern>:<replacement>. Registry fields: pib, ipn, dob, position, profile.'],
  'editor.dirtyConfirm': ['Є незбережені зміни. Закрити редактор без збереження?', 'There are unsaved changes. Close the editor without saving?'],
  'editor.testedFrom': ['URL: {url}', 'URL: {url}'],

  // ------------------------------------------------------------- help
  'help.title': ['Довідка', 'Help'],
  'help.close': ['Закрити', 'Close'],
  'help.introTitle': ['Як працює моніторинг ПЕП', 'How PEP monitoring works'],
  'help.intro': [
    '<ul><li><b>Реєстр ПЕП</b> — постійна локальна база публічних осіб. Синхронізація читає увімкнені джерела, зіставляє записи в межах джерела й оновлює картки.</li><li><b>Кілька посад</b> — усі посади однієї особи зберігаються в картці; кілька згадок у тому самому джерелі зливаються в одного ПЕП. Записи з різних джерел ніколи не зливаються.</li><li><b>Журнал змін</b> — фіксує додавання, оновлення полів, додавання/прибирання посад, зникнення й відновлення записів.</li><li><b>Автооновлення</b> працює лише поки відкрите вікно застосунку: перевірка застарілості після запуску і далі кожні N годин (типово 12).</li><li><b>Пов’язані особи</b> — ручний довідник осіб і компаній із прив’язкою до ПЕП.</li></ul>',
    '<ul><li><b>PEP Registry</b> — a persistent local database of public officials. A sync reads enabled sources, resolves records within each source and updates cards.</li><li><b>Multiple positions</b> — all positions of a person are kept in the card; repeated mentions in the same source merge into one PEP. Records from different sources are never merged.</li><li><b>Change journal</b> — records additions, field updates, added/removed positions, records going missing and being restored.</li><li><b>Auto-update</b> runs only while the application window is open: a staleness check after launch, then every N hours (12 by default).</li><li><b>Related persons</b> — a manual directory of people and companies linked to PEPs.</li></ul>',
  ],
  'help.statusTitle': ['Статуси записів', 'Record statuses'],
  'help.status': [
    '<ul><li><b>Новий</b> — запис уперше з’явився в джерелі.</li><li><b>Оновлений</b> — змінилися дані або посади (дата оновлення змінюється).</li><li><b>Перевірений</b> — під час синхронізації дані не змінилися; оновлюється лише дата перевірки.</li><li><b>Відсутній у джерелі</b> — запис зник із джерела, але <b>не видаляється</b> автоматично; якщо з’явиться знову — стане «Оновлений».</li><li>Порожній результат, помилка чи неповне завантаження джерела не змінюють дані реєстру — фіксується помилка запуску.</li></ul>',
    '<ul><li><b>New</b> — the record first appeared in the source.</li><li><b>Updated</b> — data or positions changed (the update date changes).</li><li><b>Verified</b> — data was unchanged during the sync; only the check date is updated.</li><li><b>Missing from source</b> — the record disappeared from the source but is <b>never deleted</b> automatically; if it reappears it becomes “Updated”.</li><li>An empty result, an error or a partial page fetch leaves registry data untouched and records a run error.</li></ul>',
  ],
  'help.exportTitle': ['Експорт реєстру', 'Registry export'],
  'help.export': [
    '<ul><li><b>XLSX</b> — таблиця Excel. <b>CSV</b> — UTF-8 з BOM і роздільником із налаштувань (типово «;»). <b>JSON</b> — масив об’єктів. <b>TXT</b> — вирівняний текст.</li><li>Експортуються лише відфільтровані записи або вибраний обсяг; файли зберігаються в теці <code>exports</code> у теці даних.</li><li><b>Буфер обміну:</b> звичайний текст, TSV (Excel/Sheets), Markdown, HTML-таблиця (Word/Google Docs).</li><li><b>Друк / PDF:</b> друкується лише таблиця реєстру з поточним фільтром і вибраним обсягом; у діалозі друку виберіть «Зберегти як PDF».</li></ul>',
    '<ul><li><b>XLSX</b> — Excel workbook. <b>CSV</b> — UTF-8 with BOM and the separator from settings (default “;”). <b>JSON</b> — array of objects. <b>TXT</b> — aligned plain text.</li><li>Only filtered records or the selected scope are exported; files are saved into the <code>exports</code> folder inside the data folder.</li><li><b>Clipboard:</b> plain text, TSV (Excel/Sheets), Markdown, HTML table (Word/Google Docs).</li><li><b>Print / PDF:</b> prints only the registry table with the current filter and chosen scope; pick “Save as PDF” in the print dialog.</li></ul>',
  ],
  'help.integrityTitle': ['Джерела та доброчесність', 'Sources & integrity'],
  'help.integrity': [
    '<ul><li>Застосунок читає <code>robots.txt</code> (разом із <code>Crawl-delay</code>) і не завантажує заборонені сторінки; між запитами до одного хоста витримується пауза, на 429/503 робиться одна повторна спроба.</li><li>Застосунок не обходить CAPTCHA, платні бар’єри й авторизацію та не зберігає паролі чи токени. Cookie-файл, якщо вказано в джерелі, — лише ваш локальний файл у теці даних.</li><li><b>Знімок НАЗК</b> (XML, лютий 2025) імпортується вручну в розділі «Джерела даних» і доступний лише для читання; він не бере участі в автооновленні.</li><li>Вбудовані джерела: НБУ (Рада та Правління), НАЗК (Керівництво), ЦВК (чинний склад), ВККСУ (склад Комісії), Національна рада з питань телебачення і радіомовлення (члени), Вища рада правосуддя (склад), Рахункова палата (Керівництво та Члени).</li><li>Порожня клітинка означає «даних немає» — нічого не вигадується; дати народження — в ISO (<code>1987-03-14</code>), якщо опубліковані.</li></ul>',
    '<ul><li>The application reads <code>robots.txt</code> (including <code>Crawl-delay</code>) and never fetches disallowed pages; requests to the same host are spaced out and on 429/503 one retry is made.</li><li>The application never bypasses CAPTCHAs, paywalls or authorisation, and stores no passwords or tokens. A cookie file, if a source declares one, is just your local file in the data folder.</li><li>The <b>NACP snapshot</b> (XML, February 2025) is imported manually in Data sources and is read-only; it is not part of auto-update.</li><li>Built-in sources: National Bank of Ukraine (Council and Board), NACP (Leadership), Central Election Commission (current members), High Qualification Commission of Judges (members), National Council on Television and Radio Broadcasting (members), High Council of Justice (members), Accounting Chamber (Leadership and Members).</li><li>An empty cell means “no data” — nothing is guessed; dates of birth are ISO (<code>1987-03-14</code>) when published.</li></ul>',
  ],
  'help.tomlTitle': ['Формат джерела (TOML)', 'Source format (TOML)'],
  'help.tomlNotes': [
    '<ul><li><code>kind = "html"</code> — <code>[row] selector</code> задає записи, <code>[[fields]] selector</code> — значення в межах запису; суфікс <code>@attr</code> бере атрибут, <code>+ p</code> / <code>~ p</code> — наступний / будь-який наступний елемент-сусід.</li><li><code>kind = "json"</code> — <code>[row] pointer</code> і <code>fields[].pointer</code> є JSON Pointer; <code>*</code> перебирає всі елементи масиву чи ключі об’єкта.</li><li><code>transform</code> — список перетворень: <code>trim</code>, <code>collapse_ws</code>, <code>abs_url</code>, <code>digits_only</code>, <code>lower</code>, <code>upper</code>, <code>strip_prefix:</code>, <code>strip_suffix:</code>, <code>default:</code>, <code>truncate:N</code>, <code>date_iso:dd.MM.yyyy</code>, <code>regex_replace:шаблон:заміна</code>.</li><li><code>[row] next</code> і <code>max_pages</code> — пагінація; <code>[request] delay_ms</code>, <code>headers</code>, <code>cookie_file</code> — параметри запитів.</li><li>Поля реєстру: <code>pib</code> (обов’язкове), <code>ipn</code>, <code>dob</code>, <code>position</code>, <code>profile</code>. Блок <code>[registry]</code>: <code>category</code> (national, foreign, international, related), <code>organization</code>, <code>country</code>.</li></ul>',
    '<ul><li><code>kind = "html"</code> — <code>[row] selector</code> defines records, <code>[[fields]] selector</code> extracts values inside a record; the <code>@attr</code> suffix reads an attribute, <code>+ p</code> / <code>~ p</code> address the next / any following element sibling.</li><li><code>kind = "json"</code> — <code>[row] pointer</code> and <code>fields[].pointer</code> are JSON Pointers; <code>*</code> walks every array element or object value.</li><li><code>transform</code> — a list of transformations: <code>trim</code>, <code>collapse_ws</code>, <code>abs_url</code>, <code>digits_only</code>, <code>lower</code>, <code>upper</code>, <code>strip_prefix:</code>, <code>strip_suffix:</code>, <code>default:</code>, <code>truncate:N</code>, <code>date_iso:dd.MM.yyyy</code>, <code>regex_replace:pattern:replacement</code>.</li><li><code>[row] next</code> and <code>max_pages</code> — pagination; <code>[request] delay_ms</code>, <code>headers</code>, <code>cookie_file</code> — request options.</li><li>Registry fields: <code>pib</code> (required), <code>ipn</code>, <code>dob</code>, <code>position</code>, <code>profile</code>. The <code>[registry]</code> block: <code>category</code> (national, foreign, international, related), <code>organization</code>, <code>country</code>.</li></ul>',
  ],
  'help.tomlSample': [
    'id = "my-source"\nname = "Моє джерело"\nkind = "html"\nenabled = true\nmatch = ["https://example.gov.ua/team*"]\nurl = "https://example.gov.ua/team"\n\n[registry]\ncategory = "national"\norganization = "Приклад"\ncountry = "Україна"\n\n[row]\nselector = "div.member"\n\n[[fields]]\nkey = "pib"\nlabel = "ПІБ"\nselector = "h4"\ntransform = ["collapse_ws"]\n\n[[fields]]\nkey = "position"\nlabel = "Посада"\nselector = "+ p"\ntransform = ["collapse_ws"]',
    'id = "my-source"\nname = "My source"\nkind = "html"\nenabled = true\nmatch = ["https://example.gov.ua/team*"]\nurl = "https://example.gov.ua/team"\n\n[registry]\ncategory = "national"\norganization = "Example"\ncountry = "Ukraine"\n\n[row]\nselector = "div.member"\n\n[[fields]]\nkey = "pib"\nlabel = "Full name"\nselector = "h4"\ntransform = ["collapse_ws"]\n\n[[fields]]\nkey = "position"\nlabel = "Position"\nselector = "+ p"\ntransform = ["collapse_ws"]',
  ],
};

const I18N = { uk: {}, en: {} };
Object.keys(STR).forEach(k => { I18N.uk[k] = STR[k][0]; I18N.en[k] = STR[k][1]; });

let lang = 'uk';
function t(key, vars) {
  let s = (I18N[lang] && I18N[lang][key] !== undefined) ? I18N[lang][key] : I18N.uk[key];
  if (s === undefined) s = key;
  if (vars) for (const k of Object.keys(vars)) s = s.split('{' + k + '}').join(String(vars[k]));
  return s;
}

// ===========================================================================
// Small helpers
// ===========================================================================
const $ = (sel, root) => (root || document).querySelector(sel);
const $$ = (sel, root) => Array.from((root || document).querySelectorAll(sel));

function esc(v) {
  return String(v === null || v === undefined ? '' : v)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}
function fmtBytes(n) {
  n = Number(n) || 0;
  if (n < 1024) return n + ' B';
  if (n < 1024 * 1024) return (n / 1024).toFixed(1) + ' KB';
  return (n / 1024 / 1024).toFixed(1) + ' MB';
}
function fmtTime(ms) {
  if (!ms) return '';
  try { return new Date(ms).toLocaleString(lang === 'en' ? 'en-GB' : 'uk-UA', { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit' }); }
  catch (e) { try { return new Date(ms).toISOString(); } catch (e2) { return ''; } }
}
function fmtDate(ms) {
  if (!ms) return '';
  try { return new Date(ms).toLocaleDateString(lang === 'en' ? 'en-GB' : 'uk-UA', { day: '2-digit', month: '2-digit', year: 'numeric' }); }
  catch (e) { return fmtTime(ms); }
}
function fmtDur(ms) {
  ms = Math.max(0, Number(ms) || 0);
  const total = Math.round(ms / 1000);
  if (total < 60) return t('hist.sec', { n: total });
  const m = Math.floor(total / 60), s = total % 60;
  return t('hist.minSec', { m: m, s: s });
}
function isoStamp(ms) {
  const d = new Date(ms || Date.now());
  try { return d.toISOString(); } catch (e) { return ''; }
}
function truncate(s, n) {
  s = String(s === null || s === undefined ? '' : s);
  return s.length > n ? s.slice(0, n - 1) + '…' : s;
}
function debounce(fn, ms) {
  let tm = null;
  return function () {
    const args = arguments, self = this;
    clearTimeout(tm);
    tm = setTimeout(() => fn.apply(self, args), ms);
  };
}
function hostOf(url) {
  try { return new URL(url).host; } catch (e) { return ''; }
}
function looksLikeUrl(s) {
  return /^(https?:\/\/|www\.)\S+$/i.test(String(s || '').trim());
}
function norm(s) {
  return String(s === null || s === undefined ? '' : s).toLowerCase().replace(/[\u2019\u2018\u02bc\u201b`]/g, "'").replace(/\s+/g, ' ').trim();
}
function safeStore(key, value) { try { localStorage.setItem(key, value); return true; } catch (e) { return false; } }
function safeRead(key) { try { return localStorage.getItem(key); } catch (e) { return null; } }

const BUILTIN_IDS = new Set(['nbu', 'nazk', 'cvk', 'vkksu', 'nrada', 'hcj', 'rp', 'rp-cleni']);
const LS_LAST_PEP = 'avgd.lastPep.v1';
// Synthetic read-only source holding the offline NACP XML snapshot.
const SNAPSHOT_SOURCE_ID = 'nazk-shortpep';

const STATUS_KEYS = { new: 'status.new', updated: 'status.updated', verified: 'status.verified', missing: 'status.missing', done: 'status.done', partial: 'status.partial', error: 'status.error', running: 'status.running', skipped: 'status.skipped', pending: 'status.pending' };
const CAT_KEYS = { national: 'cat.national', foreign: 'cat.foreign', international: 'cat.international', related: 'cat.related' };
const TRIG_KEYS = { manual: 'trig.manual', auto: 'trig.auto', url: 'trig.url', import: 'trig.import' };
const ACT_KEYS = { created: 'act.created', updated: 'act.updated', position_added: 'act.position_added', position_removed: 'act.position_removed', missing: 'act.missing', restored: 'act.restored' };
const FIELD_KEYS = { pib: 'field.pib', ipn: 'field.ipn', dob: 'field.dob', profile_url: 'field.profile_url', category: 'field.category', organization: 'field.organization', country: 'field.country', status: 'field.status', position: 'field.position', profile: 'field.profile' };
const KIND_KEYS = { person: 'kind.person', company: 'kind.company' };
const REG_CATS = ['national', 'foreign', 'international', 'related'];
const REG_STATUSES = ['new', 'updated', 'verified', 'missing'];
const ACTIONS = ['created', 'updated', 'position_added', 'position_removed', 'missing', 'restored'];

function statusLabel(st) { return STATUS_KEYS[st] ? t(STATUS_KEYS[st]) : (st || ''); }
function statusBadge(st) { return '<span class="badge status-' + esc(st || 'pending') + '">' + esc(statusLabel(st)) + '</span>'; }
function categoryLabel(cat) { return CAT_KEYS[cat] ? t(CAT_KEYS[cat]) : (cat || ''); }
function categoryBadge(cat) {
  if (!cat) return '';
  const cls = CAT_KEYS[cat] ? 'cat-' + cat : 'cat-plain';
  return '<span class="badge ' + cls + '">' + esc(categoryLabel(cat)) + '</span>';
}
function triggerLabel(tr) { return TRIG_KEYS[tr] ? t(TRIG_KEYS[tr]) : (tr || ''); }
function actionLabel(a) { return ACT_KEYS[a] ? t(ACT_KEYS[a]) : (a || ''); }
function kindLabel(k) { return KIND_KEYS[k] ? t(KIND_KEYS[k]) : (k || ''); }
function fieldLabel(f) { return FIELD_KEYS[f] ? t(FIELD_KEYS[f]) : (f || ''); }
function kindBadge(k) { return '<span class="badge ' + (k === 'company' ? 'soft-accent' : 'soft-muted') + '">' + esc(kindLabel(k)) + '</span>'; }

const ERR_KEYS = { offline: 'err.offline', network_error: 'err.siteNetwork', timeout: 'err.timeout', robots_disallowed: 'err.robots', source_not_found: 'err.sourceNotFound', bad_json: 'err.badJson', invalid_input: 'err.invalidUrl' };
function localizeError(e) {
  if (!e) return t('err.unknown');
  if (lang === 'en' && e.code && ERR_KEYS[e.code]) {
    // invalid_input may carry a more specific server message; show it in either language
    if (e.code === 'invalid_input' && e.message) return e.message;
    return t(ERR_KEYS[e.code]);
  }
  return e.message || t('err.unknown');
}

// ===========================================================================
// State
// ===========================================================================
function defaultSettings() {
  return { lang: 'uk', theme: 'system', default_format: 'xlsx', csv_sep: ';', extra_columns: false, auto_sync: true, sync_interval_hours: 12, check_updates: true, skipped_version: '' };
}
const state = {
  route: 'dashboard',
  routeQuery: {},
  settings: defaultSettings(),
  health: null,
  sources: [],
  sourceErrors: [],
  sourcesLoaded: false,
  offline: false,

  registry: {
    loaded: false, loading: false, error: null,
    persons: [], total: 0, page: 1, size: 50, filtered: false,
    stats: { total: 0, new_today: 0, updated_today: 0, missing: 0, last_sync_at: null },
    sources: [], syncActive: false, seedAvailable: false,
    q: '', category: '', status: '', source: '', dateRange: '', sort: { key: null, dir: 1 },
    selection: { all: false, ids: new Set(), excluded: new Set() },
  },

  syncJob: null,          // job currently tracked or last finished in-session
  syncTrackingId: null,
  syncPoll: null,
  syncFinishedSeen: null,
  syncDismissed: null,

  dash: { changes: [], runs: [], loaded: false },

  hist: { tab: 'runs', runs: [], runsTotal: 0, runsOffset: 0, runsLimit: 30, runsLoading: false, runsLoaded: false, runsError: null,
          changes: [], changesTotal: 0, changesOffset: 0, changesLimit: 50, action: '', q: '', changesLoading: false, changesLoaded: false, changesError: null },

  rel: { loaded: false, loading: false, items: [], q: '', kind: '', error: null },
  relModal: null,         // { mode, id, kind, name, relation, note, source_url, person_id, pepQuery, pepList, pepCurrent, pepSeq, busy, error }

  person: { open: false, id: null, loading: false, data: null, error: null, changesShown: 20 },

  urlModal: null,         // { input, busy, result, error }
  runModal: null,         // { id, loading, run, error }

  backups: { loaded: false, items: [], dir: '', db_path: '', db_size: 0, err: '' },

  exp: { scope: 'all', state: 'idle', error: null, last: null, list: null, listLoaded: false, busy: false, meta: null },
  expSepBusy: false,

  sourcesUi: { open: false, query: '', editing: null, test: null, testing: false, testError: null, saving: false, error: null, busy: false, dirty: false, prefilled: false },

  snapshotImport: { busy: false, id: '', name: '', error: null },

  update: { info: null, loading: false, autoDone: false, poll: null },
  diag: null,

  modal: null,            // { type: 'help' | 'export' | 'url' | 'related' | 'run' | 'update' }
  personBackdrop: false,
};

// ===========================================================================
// API helper
// ===========================================================================
async function api(path, opts) {
  opts = opts || {};
  const init = { method: opts.method || 'GET', headers: {} };
  if (opts.body !== undefined) {
    init.headers['Content-Type'] = 'application/json';
    init.body = JSON.stringify(opts.body);
  }
  let resp;
  try {
    resp = await fetch(path, init);
  } catch (e) {
    const err = new Error(t('err.offline'));
    err.code = 'offline';
    throw err;
  }
  let data = null;
  const text = await resp.text();
  if (text) {
    try { data = JSON.parse(text); } catch (e) { data = null; }
  }
  if (!resp.ok || (data && data.ok === false)) {
    const be = (data && data.error) || {};
    const err = new Error(be.message || (text && text.length < 300 ? text : ('HTTP ' + resp.status)));
    err.code = be.code || ('http_' + resp.status);
    err.detail = be.detail || null;
    err.status = resp.status;
    throw err;
  }
  if (data === null) {
    const err = new Error(t('err.badJson'));
    err.code = 'bad_json';
    throw err;
  }
  if (state.offline) { state.offline = false; paintSync(); }
  return data;
}

// ===========================================================================
// Toasts / clipboard & tiny helpers
// ===========================================================================
function toast(msg, kind) {
  const root = $('#toasts');
  if (!root) return;
  const el = document.createElement('div');
  el.className = 'toast' + (kind ? ' ' + kind : '');
  el.textContent = msg;
  root.appendChild(el);
  requestAnimationFrame(() => el.classList.add('show'));
  setTimeout(() => {
    el.classList.remove('show');
    setTimeout(() => { if (el.parentNode) el.parentNode.removeChild(el); }, 220);
  }, kind === 'err' ? 5200 : 3200);
}

async function copyText(text, okMsg) {
  let ok = false;
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(text);
      ok = true;
    }
  } catch (e) { ok = false; }
  if (!ok) {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.left = '-9999px';
    document.body.appendChild(ta);
    ta.select();
    try { ok = document.execCommand('copy'); } catch (e) { ok = false; }
    document.body.removeChild(ta);
  }
  if (ok) { if (okMsg) toast(okMsg, 'ok'); }
  else toast(t('toast.copyFailed'), 'err');
  return ok;
}

function sourceDisplayName(s) {
  if (!s) return '';
  return (lang === 'en' && s.name_en) ? s.name_en : (s.name || s.id || '');
}
function sourceObj(id) {
  if (!id) return null;
  return (state.sources || []).find(s => s.id === id) || (state.registry.sources || []).find(s => s.id === id) || null;
}
function sourceName(id, fallback) {
  if (!id) return fallback || '';
  const s = sourceObj(id);
  if (s) return sourceDisplayName(s) || fallback || id;
  return fallback || id;
}
function lastSyncAt() {
  const a = (state.registry.stats && state.registry.stats.last_sync_at) || 0;
  const b = (state.health && state.health.last_sync_at) || 0;
  return Math.max(a, b);
}
function enabledSourceCount() {
  const list = (state.sources && state.sources.length) ? state.sources : (state.registry.sources || []);
  // The offline snapshot is always available but is not an HTTP source, so it
  // does not count towards "N enabled sources" or the auto-sync schedule.
  return list.filter(s => s.enabled && !s.snapshot).length;
}
function registrySources() {
  return (state.sources && state.sources.length) ? state.sources : (state.registry.sources || []);
}
function isSnapshotSource(s) { return !!(s && s.snapshot); }
function isSnapshotId(id) {
  return id === SNAPSHOT_SOURCE_ID || !!registrySources().find(s => s && s.id === id && s.snapshot);
}
function snapshotActionLabel(s) {
  return (s && (s.last_import_at || Number(s.person_count) > 0)) ? t('snap.replaceBtn') : t('snap.importBtn');
}
function snapshotMetaBits(s) {
  return [
    s.id,
    t('snap.records', { n: Number(s.person_count) || 0 }),
    s.last_import_at ? t('snap.lastImport', { time: fmtTime(s.last_import_at) }) : t('snap.neverImported'),
  ];
}

// ===========================================================================
// Theme & language
// ===========================================================================
const mqSystem = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
function resolvedTheme() {
  const th = state.settings.theme || 'system';
  if (th === 'dark') return 'dark';
  if (th === 'light') return 'light';
  return (mqSystem && mqSystem.matches) ? 'dark' : 'light';
}
function applyTheme() {
  document.documentElement.setAttribute('data-theme', resolvedTheme());
}
if (mqSystem) {
  const onMq = () => { if ((state.settings.theme || 'system') === 'system') applyTheme(); };
  if (mqSystem.addEventListener) mqSystem.addEventListener('change', onMq);
  else if (mqSystem.addListener) mqSystem.addListener(onMq);
}

function applyLangStatic() {
  document.documentElement.lang = lang;
  document.title = t('doc.title') + ' — ' + t('title.' + state.route);
  $$('[data-i18n]').forEach(el => { el.textContent = t(el.getAttribute('data-i18n')); });
  $$('[data-i18n-title]').forEach(el => { el.title = t(el.getAttribute('data-i18n-title')); });
  const bl = $('#btn-lang');
  if (bl) {
    bl.textContent = lang === 'uk' ? 'EN' : 'УКР';
    bl.title = lang === 'uk' ? 'Switch to English' : 'Перемкнути на українську';
  }
  const tt = $('#top-title');
  if (tt) tt.textContent = t('title.' + state.route);
  const pc = $('#person-close'); if (pc) { pc.setAttribute('aria-label', t('person.close')); pc.title = t('person.close'); }
  const sc = $('#so-close'); if (sc) { sc.setAttribute('aria-label', t('common.close')); sc.title = t('common.close'); }
  paintSync();
}

function setLanguage(next, persist) {
  next = next === 'en' ? 'en' : 'uk';
  const changed = lang !== next;
  lang = next;
  state.settings.lang = next;
  applyLangStatic();
  if (changed) {
    renderView();
    loadRouteData();
    if (state.person.open) renderPersonPanel();
    if (state.sourcesUi.open) renderSourcesPanel();
    if (state.modal) renderModal();
    renderUpdateBanner();
  }
  if (persist) saveSettings({ lang: next });
}

// ===========================================================================
// Settings persistence / health / sources
// ===========================================================================
async function saveSettings(patch) {
  const next = Object.assign({}, state.settings, patch);
  try {
    const res = await api('/api/settings', { method: 'PUT', body: next });
    state.settings = Object.assign(defaultSettings(), res.settings || {});
    applyTheme();
    paintSync();
    return true;
  } catch (e) {
    toast(localizeError(e), 'err');
    return false;
  }
}

async function loadHealth() {
  try {
    const h = await api('/api/health');
    state.health = h;
    state.offline = false;
    if (h.settings && !state.settingsLoaded) {
      state.settings = Object.assign(defaultSettings(), h.settings);
      state.settingsLoaded = true;
    }
  } catch (e) {
    state.offline = true;
  }
  if (state.route === 'settings') renderSettingsData();
  paintSync();
}

async function loadSources() {
  try {
    const data = await api('/api/sources');
    state.sources = data.sources || [];
    state.sourceErrors = data.errors || [];
    state.sourcesLoaded = true;
  } catch (e) {
    state.sourceErrors = [t('sources.loadError', { msg: localizeError(e) })];
  }
  paintSourcesViews();
}

function paintSourcesViews() {
  const dsb = $('#dash-sources-body');
  if (dsb) dsb.innerHTML = dashSourcesRowsHtml();
  const ss = $('#settings-sources');
  if (ss) ss.innerHTML = settingsSourcesHtml();
  if ($('#reg-source-slot')) renderRegSourceSelect();
  if (state.sourcesUi.open && !state.sourcesUi.editing) {
    const sl = $('#src-list');
    if (sl) renderSrcList();
  }
  paintSync();
}

async function afterSourcesChanged() {
  await loadSources();
  await fetchRegistry(true);
  loadHealth();
}

// ===========================================================================
// Sync manager (single active job, polling + watcher for auto-sync)
// ===========================================================================
function jobKey(job) { return String(job.id) + ':' + String(job.finished_at || 0); }
function syncRunning() { return !!(state.syncJob && state.syncJob.status === 'running'); }
function hasEnabledSource() { return enabledSourceCount() > 0; }

function visibleJob() {
  const job = state.syncJob;
  if (!job) return null;
  if (job.status === 'running') return job;
  if (state.syncDismissed === job.id) return null;
  return job;
}

function onSyncFinished(job) {
  if (!job) return;
  if (job.status === 'done') {
    toast(t('sync.toastDone', { 'new': job.new_count || 0, updated: job.updated_count || 0, verified: job.verified_count || 0, missing: job.missing_count || 0 }), 'ok');
  } else if (job.status === 'partial') {
    toast(t('sync.toastPartial', { 'new': job.new_count || 0, updated: job.updated_count || 0, missing: job.missing_count || 0 }), '');
  } else {
    let msg = job.error || '';
    if (!msg) {
      const bad = (job.sources || []).find(s => s.state === 'error' && s.error);
      if (bad) msg = bad.error;
    }
    toast(t('sync.toastFailed', { msg: msg || t('err.unknown') }), 'err');
  }
  fetchRegistry(true);
  loadHealth();
  if (state.route === 'dashboard') loadDashExtras();
  else if (state.route === 'history') { loadRuns(); loadChanges(); }
  else if (state.route === 'settings') loadBackups();
  if (state.person.open && state.person.id) loadPerson(state.person.id, true);
}

function stopSyncPoll() {
  if (state.syncPoll) { clearInterval(state.syncPoll); state.syncPoll = null; }
}
function startSyncPoll(id) {
  stopSyncPoll();
  state.syncTrackingId = id;
  state.syncPoll = setInterval(async () => {
    if (state.syncTrackingId !== id) { stopSyncPoll(); return; }
    try {
      const r = await api('/api/registry/sync/' + encodeURIComponent(id));
      const job = r.job || null;
      if (!job) return;
      if (state.syncTrackingId !== id) return;
      if (job.status === 'running') {
        state.syncJob = job;
        paintSync();
      } else {
        handleFinishedJob(job);
      }
    } catch (e) {
      if (e && (e.code === 'not_found' || e.status === 404)) {
        stopSyncPoll();
        state.syncTrackingId = null;
      }
    }
  }, 650);
}

function handleFinishedJob(job) {
  stopSyncPoll();
  state.syncTrackingId = null;
  state.syncJob = job;
  const key = jobKey(job);
  paintSync();
  if (state.syncFinishedSeen === key) return;
  state.syncFinishedSeen = key;
  onSyncFinished(job);
}

function adoptSync(job) {
  if (!job) return;
  state.syncJob = job;
  if (job.status === 'running') {
    state.syncDismissed = null;
    if (state.syncTrackingId !== job.id) startSyncPoll(job.id);
    paintSync();
  } else {
    handleFinishedJob(job);
  }
}

async function startSync(sourceIds, trigger) {
  try {
    const body = { trigger: trigger || 'manual' };
    if (sourceIds && sourceIds.length) body.source_ids = sourceIds;
    const r = await api('/api/registry/sync', { method: 'POST', body: body });
    if (r.started) toast(t('reg.syncStarted'), 'ok');
    else toast(t('reg.syncAlready'), '');
    if (r.job) adoptSync(r.job);
    return r;
  } catch (e) {
    toast(localizeError(e), 'err');
    return null;
  }
}

let syncWatcherStarted = false;
async function watchSync() {
  if (state.offline) return;
  let r;
  try { r = await api('/api/registry/sync'); } catch (e) { return; }
  const job = r.job || null;
  if (!job) return;
  if (job.status === 'running') {
    if (!state.syncJob || state.syncJob.id !== job.id || state.syncJob.status !== 'running') {
      adoptSync(job);
    } else if (state.syncTrackingId !== job.id) {
      startSyncPoll(job.id);
    }
  } else {
    const key = jobKey(job);
    if (state.syncFinishedSeen !== key) {
      if (!state.syncJob || state.syncJob.id !== job.id) handleFinishedJob(job);
    }
  }
}
function startSyncWatcher() {
  if (syncWatcherStarted) return;
  syncWatcherStarted = true;
  setInterval(watchSync, 4000);
}
async function initSyncState() {
  try {
    const r = await api('/api/registry/sync');
    if (r.last_sync_at) {
      state.registry.stats.last_sync_at = r.last_sync_at;
      if (state.health) state.health.last_sync_at = r.last_sync_at;
    }
    const job = r.job || null;
    if (job) {
      if (job.status === 'running') {
        state.syncJob = job;
        state.syncDismissed = null;
        startSyncPoll(job.id);
      } else {
        state.syncFinishedSeen = jobKey(job);
      }
    }
  } catch (e) { /* ignore */ }
  startSyncWatcher();
  paintSync();
}

function syncNowInner() {
  if (syncRunning()) return '<span class="spinner xs"></span>' + esc(t('sync.runningShort'));
  return esc(t('dash.syncNow'));
}

function autoIntervalHours() {
  const n = Number(state.settings && state.settings.sync_interval_hours);
  return (isFinite(n) && n >= 1 && n <= 168) ? Math.round(n) : 12;
}
function autoSyncLine() {
  const s = state.settings || {};
  if (!s.auto_sync) return t('dash.autoOff');
  const n = autoIntervalHours();
  const last = lastSyncAt();
  const next = last ? last + n * 3600 * 1000 : null;
  return t('dash.nextSync', { time: next ? fmtTime(next) : t('dash.autoOnLaunch') }) + ' · ' + t('dash.autoInterval', { n: n });
}

function syncStripHtml(job) {
  if (!job) return '';
  const running = job.status === 'running';
  const cls = running ? '' : (job.status === 'done' ? 'done' : (job.status === 'partial' ? 'partial' : 'err'));
  const total = job.sources_total || 0, done = job.sources_done || 0;
  const pct = total ? Math.max(0, Math.min(100, Math.round(done / total * 100))) : 0;
  const counts = t('sync.counts', { 'new': job.new_count || 0, updated: job.updated_count || 0, verified: job.verified_count || 0, missing: job.missing_count || 0 });
  const out = [];
  out.push('<div class="sync-strip ' + cls + '">');
  if (running) out.push('<span class="spinner xs"></span>');
  out.push('<div class="sync-strip-main">');
  const title = running
    ? (job.trigger === 'auto' ? t('sync.titleAuto') : t('sync.title'))
    : (job.status === 'done' ? t('sync.finished') : (job.status === 'partial' ? t('sync.finishedPartial') : t('sync.failed')));
  out.push('<div class="sync-strip-title"><span>' + esc(title) + '</span>');
  if (total) out.push('<span class="chip">' + esc(t('sync.progress', { done: done, total: total })) + '</span>');
  if (job.rows_total) out.push('<span class="chip">' + esc(t('sync.rows', { n: job.rows_total })) + '</span>');
  out.push('</div>');
  if (running) {
    const cur = job.current ? sourceName(job.current) : '';
    out.push('<div class="sync-strip-sub">' + esc(cur ? t('sync.current', { name: cur }) : t('sync.wait')) + '</div>');
  } else {
    out.push('<div class="sync-strip-sub">' + esc(counts) + '</div>');
    const errs = [];
    if (job.error) errs.push(job.error);
    for (const s of (job.sources || [])) {
      if (s.state === 'error' && s.error) errs.push((sourceName(s.source_id) || s.name || s.source_id) + ': ' + s.error);
    }
    if (errs.length) out.push('<div class="sync-strip-sub">' + esc(t('sync.error', { msg: errs.join('; ') })) + '</div>');
  }
  if (running && total) out.push('<div class="sync-bar"><div class="sync-fill" style="width:' + pct + '%"></div></div>');
  const srcs = job.sources || [];
  if (srcs.length) {
    out.push('<div class="sync-strip-src">' + srcs.map(s => {
      const nm = sourceName(s.source_id, s.name || s.source_id) || s.source_id;
      const suffix = (s.state === 'done' || s.state === 'error' || s.state === 'skipped') ? ' · ' + (s.rows || 0) : '';
      const tip = (s.error ? s.error + ' · ' : '') + t('sync.rows', { n: s.rows || 0 });
      return '<span class="sync-src-chip ' + esc(s.state || '') + '" title="' + esc(tip) + '">' + esc(nm) + esc(suffix) + '</span>';
    }).join('') + '</div>');
  }
  out.push('</div>');
  const acts = [];
  if (!running && job.run_id) acts.push('<button type="button" class="btn sm" data-act="open-run" data-run-id="' + esc(job.run_id) + '">' + esc(t('sync.details')) + '</button>');
  if (!running) acts.push('<button type="button" class="btn sm ghost" data-act="sync-dismiss">' + esc(t('sync.hide')) + '</button>');
  if (acts.length) out.push('<div class="sync-strip-actions">' + acts.join('') + '</div>');
  out.push('</div>');
  return out.join('');
}

function dashSyncCardInner() {
  const job = visibleJob();
  const out = [];
  out.push('<div class="card-head"><h3 class="card-title">' + esc(t('dash.syncTitle')) + '</h3>');
  out.push('<button type="button" class="btn sm primary" data-act="sync-now" data-sync-now' + (syncRunning() ? ' disabled' : '') + '>' + syncNowInner() + '</button></div>');
  if (job) {
    out.push('<div class="card-body">' + syncStripHtml(job) + '</div>');
  } else {
    const last = lastSyncAt();
    out.push('<div class="card-body stack" style="gap:6px">' +
      '<div class="sync-note">' + esc(t('dash.lastSync', { time: last ? fmtTime(last) : t('dash.neverSynced') })) + '</div>' +
      '<div class="sync-note">' + esc(autoSyncLine()) + '</div></div>');
  }
  return out.join('');
}

function dashAutoHtml() {
  const s = state.settings || {};
  const on = !!s.auto_sync;
  return '<div class="card-body stack" style="gap:8px">' +
    '<div class="sync-line">' + (on
      ? '<span class="idle-ok"><span class="dot"></span>' + esc(t('dash.autoInterval', { n: autoIntervalHours() })) + '</span>'
      : '<span class="idle-off"><span class="dot"></span>' + esc(t('dash.autoOff')) + '</span>') + '</div>' +
    '<div class="sync-note">' + esc(on ? autoSyncLine() : t('dash.autoOffSub')) + '</div>' +
    '<div class="row-wrap"><a class="btn sm" href="#/settings">' + esc(t('nav.settings')) + '</a></div>' +
    '</div>';
}

function dashSourcesRowsHtml() {
  const list = registrySources();
  if (!list.length) return '<div class="feed-empty">' + esc(t('set.sourcesNone')) + '</div>';
  const job = syncRunning() ? state.syncJob : null;
  const prog = {};
  if (job && job.sources) for (const s of job.sources) prog[s.source_id] = s;
  const rows = list.map(s => {
    if (isSnapshotSource(s)) {
      const si = state.snapshotImport;
      const busy = si.busy && si.id === s.id;
      return '<div class="src-row is-snapshot">' +
        '<div class="src-row-main"><div class="src-row-name">' + esc(sourceDisplayName(s) || s.id) +
        ' <span class="badge builtin">' + esc(t('snap.badge')) + '</span>' +
        '</div><div class="src-row-meta">' + esc(snapshotMetaBits(s).join(' · ')) + '</div></div>' +
        '<div class="src-row-state">' + (busy ? '<span class="spinner xs"></span><span class="src-count">' + esc(t('snap.importing')) + '</span>' : '') + '</div>' +
        '<div class="src-row-actions">' +
        '<button type="button" class="btn sm ghost" data-act="snapshot-open"' + (busy ? ' disabled' : '') + '>' + esc(t('snap.importBtn')) + '</button>' +
        '</div></div>';
    }
    const st = prog[s.id];
    let stateHtml = '';
    if (st) {
      if (st.state === 'running') stateHtml = '<span class="spinner xs"></span><span class="src-count">' + esc(t('sync.rows', { n: st.rows || 0 })) + '</span>';
      else if (st.state === 'error') stateHtml = '<span class="badge soft-err" title="' + esc(st.error || '') + '">' + esc(t('status.error')) + '</span>';
      else if (st.state === 'skipped') stateHtml = '<span class="badge soft-warn">' + esc(t('status.skipped')) + '</span>';
      else stateHtml = '<span class="badge soft-ok">' + esc(t('status.done')) + '</span><span class="src-count">' + esc(t('sync.rows', { n: st.rows || 0 })) + '</span>';
    } else if (!s.enabled) {
      stateHtml = '<span class="badge soft-muted">' + esc(t('set.disabled')) + '</span>';
    } else if (!syncRunning()) {
      stateHtml = '<button type="button" class="btn sm ghost" data-act="sync-source" data-id="' + esc(s.id) + '">' + esc(t('sync.sourceTitle')) + '</button>';
    }
    const reg = s.registry || null;
    const metaBits = [s.id];
    if (reg && reg.category) metaBits.push(categoryLabel(reg.category));
    if (s.url) metaBits.push(truncate(s.url, 46));
    return '<div class="src-row' + (s.enabled ? '' : ' disabled') + '">' +
      '<div class="src-row-main"><div class="src-row-name">' + esc(sourceDisplayName(s) || s.id) +
      ((s.builtin === false || (state.sourcesLoaded && !s.builtin)) ? ' <span class="badge custom">' + esc(t('sources.custom')) + '</span>' : '') +
      '</div><div class="src-row-meta">' + esc(metaBits.join(' · ')) + '</div></div>' +
      '<div class="src-row-state">' + stateHtml + '</div>' +
      '<div class="src-row-actions">' +
      (s.snapshot ? '' : '<button type="button" class="btn sm ghost" data-act="edit-source" data-id="' + esc(s.id) + '" title="' + esc(t('sources.edit')) + '">' + esc(t('sources.edit')) + '</button>') +
      '</div></div>';
  }).join('');
  return rows;
}

function paintSync() {
  const job = visibleJob();
  const running = syncRunning();
  // offline note (plain text, shown only when the local server is unreachable)
  const off = $('#offline-note');
  if (off) {
    off.textContent = state.offline ? t('offline.note') : '';
    off.classList.toggle('hidden', !state.offline);
  }
  // registry strip
  const strip = $('#reg-sync-strip');
  if (strip) {
    const html = job ? syncStripHtml(job) : '';
    strip.innerHTML = html;
    strip.classList.toggle('hidden', !html);
  }
  // dashboard sync card
  const card = $('#dash-sync-card');
  if (card) card.innerHTML = dashSyncCardInner();
  // dashboard sources rows
  const dsb = $('#dash-sources-body');
  if (dsb) dsb.innerHTML = dashSourcesRowsHtml();
  // dashboard auto card
  const da = $('#dash-auto');
  if (da) da.innerHTML = dashAutoHtml();
  // sync-now buttons
  $$('[data-sync-now]').forEach(btn => {
    btn.disabled = running;
    btn.innerHTML = syncNowInner();
  });
  // settings sync info
  const ssi = $('#settings-sync-info');
  if (ssi) ssi.innerHTML = settingsSyncInfoHtml();
  // dash empty state (button state depends on running)
  const de = $('#dash-empty');
  if (de && state.route === 'dashboard') de.innerHTML = dashEmptyHtml();
}

// ===========================================================================
// Router
// ===========================================================================
const ROUTES = ['dashboard', 'registry', 'history', 'related', 'settings'];
function parseHash() {
  const raw = String(location.hash || '').replace(/^#\/?/, '');
  const qi = raw.indexOf('?');
  const pathPart = qi >= 0 ? raw.slice(0, qi) : raw;
  const queryPart = qi >= 0 ? raw.slice(qi + 1) : '';
  const route = (pathPart.split('/')[0] || 'dashboard').toLowerCase();
  const q = {};
  if (queryPart) {
    queryPart.split('&').forEach(pair => {
      if (!pair) return;
      const eq = pair.indexOf('=');
      const k = eq >= 0 ? pair.slice(0, eq) : pair;
      const v = eq >= 0 ? pair.slice(eq + 1) : '';
      try { q[decodeURIComponent(k)] = decodeURIComponent(v.replace(/\+/g, ' ')); } catch (e) { q[k] = v; }
    });
  }
  return { route: route, query: q };
}

function applyRouteUi() {
  $$('.nav-item[data-route]').forEach(el => el.classList.toggle('active', el.getAttribute('data-route') === state.route));
  const tt = $('#top-title');
  if (tt) tt.textContent = t('title.' + state.route);
  document.title = t('doc.title') + ' — ' + t('title.' + state.route);
}

function closeTransientForNav() {
  if (state.modal) { state.modal = null; renderModal(); }
  if (state.person.open) closePerson(true);
  if (state.runModal) state.runModal = null;
  if (state.urlModal) state.urlModal = null;
}

function onHashChange() {
  const parsed = parseHash();
  closeTransientForNav();
  if (!ROUTES.includes(parsed.route)) {
    try { history.replaceState(null, '', '#/dashboard'); } catch (e) { /* ignore */ }
    state.route = 'dashboard';
    state.routeQuery = {};
  } else {
    state.route = parsed.route;
    state.routeQuery = parsed.query || {};
  }
  applyRouteUi();
  renderView();
  loadRouteData();
  window.scrollTo(0, 0);
}

function navigate(route, query) {
  let h = '#/' + route;
  if (query && typeof query === 'string') h += '?' + query;
  else if (query && typeof query === 'object') {
    const parts = [];
    for (const k of Object.keys(query)) {
      if (query[k] === undefined || query[k] === null || query[k] === '') continue;
      parts.push(encodeURIComponent(k) + '=' + encodeURIComponent(query[k]));
    }
    if (parts.length) h += '?' + parts.join('&');
  }
  if (location.hash === h) onHashChange();
  else location.hash = h;
}

function renderView() {
  const v = $('#view');
  if (!v) return;
  if (state.route === 'dashboard') renderDashboard();
  else if (state.route === 'registry') renderRegistry();
  else if (state.route === 'history') renderHistory();
  else if (state.route === 'related') renderRelated();
  else if (state.route === 'settings') renderSettings();
  else v.innerHTML = '';
  applyRouteUi();
}

function loadRouteData() {
  if (state.route === 'dashboard') loadDashExtras();
  else if (state.route === 'registry') fetchRegistry();
  else if (state.route === 'history') {
    if (state.hist.tab === 'changes') loadChanges();
    else loadRuns();
  } else if (state.route === 'related') loadRelated();
  else if (state.route === 'settings') loadSettingsData();
}

// ===========================================================================
// Dashboard
// ===========================================================================
function renderDashStats() {
  const el = $('#dash-stats');
  if (!el) return;
  const st = state.registry.stats || {};
  const last = lastSyncAt();
  const cards = [
    ['accent', 'dash.statTotal', st.total || 0, t('dash.statTotalSub', { time: last ? fmtTime(last) : t('dash.neverSynced') })],
    ['ok', 'dash.statNew', st.new_today || 0, t('dash.statNewSub')],
    ['warn', 'dash.statUpdated', st.updated_today || 0, t('dash.statUpdatedSub')],
    ['err', 'dash.statMissing', st.missing || 0, t('dash.statMissingSub')],
  ];
  el.innerHTML = cards.map(c =>
    '<div class="stat-card ' + c[0] + '"><div class="stat-label">' + esc(t(c[1])) + '</div>' +
    '<div class="stat-value">' + esc(c[2]) + '</div><div class="stat-sub" title="' + esc(c[3]) + '">' + esc(c[3]) + '</div></div>'
  ).join('');
}

function dashEmptyHtml() {
  if (!(state.registry.stats && state.registry.stats.total > 0)) {
    const enabled = hasEnabledSource();
    const running = syncRunning();
    return '<div class="card empty-card"><div class="empty-state">' +
      '' +
      '<h2 class="empty-title">' + esc(t('dash.emptyTitle')) + '</h2>' +
      '<p class="empty-text">' + esc(enabled ? t('dash.emptyText') : t('dash.emptyNoSources')) + '</p>' +
      '<div class="empty-actions">' +
      (enabled && !running ? '<button type="button" class="btn primary" data-act="sync-now" data-sync-now>' + syncNowInner() + '</button>' : '') +
      '<button type="button" class="btn" data-act="sources-open">' + esc(t('dash.manageSources')) + '</button>' +
      '</div></div></div>';
  }
  return '';
}

function changeSummary(c) {
  if (!c) return '';
  if (c.action === 'updated' && c.field) {
    return fieldLabel(c.field) + ': ' + (c.old_value || '—') + ' → ' + (c.new_value || '—');
  }
  if (c.action === 'position_added') return c.new_value || '';
  if (c.action === 'position_removed') return c.old_value || '';
  return '';
}

function changeFeedItem(c) {
  const summary = changeSummary(c);
  return '<div class="feed-item clickable" data-person-id="' + esc(c.person_id) + '" title="' + esc(t('hist.openPerson')) + '">' +
    '<div class="feed-main"><div class="feed-top">' +
    '<span class="badge soft-accent">' + esc(actionLabel(c.action)) + '</span>' +
    '<span class="feed-name">' + esc(c.pib || c.person_code || '') + '</span>' +
    '</div>' +
    (summary ? '<div class="feed-meta">' + esc(truncate(summary, 140)) + '</div>' : '') +
    '<div class="feed-meta">' + esc(c.person_code || '') + ' · ' + esc(sourceName(c.source_id)) + '</div>' +
    '</div><div class="feed-time">' + esc(fmtTime(c.at)) + '</div></div>';
}

function runFeedItem(r) {
  const dur = (r.finished_at && r.started_at) ? fmtDur(r.finished_at - r.started_at) : '';
  const counts = t('sync.counts', { 'new': r.new_count || 0, updated: r.updated_count || 0, verified: r.verified_count || 0, missing: r.missing_count || 0 });
  return '<div class="feed-item clickable" data-act="open-run" data-run-id="' + esc(r.id) + '">' +
    '<div class="feed-main"><div class="feed-top">' +
    '<span class="badge trigger">' + esc(triggerLabel(r.trigger)) + '</span>' +
    '<span class="feed-name">#' + esc(r.id) + '</span>' + statusBadge(r.status) +
    '</div><div class="feed-meta">' + esc(counts) + (dur ? ' · ' + esc(dur) : '') + '</div>' +
    (r.error ? '<div class="feed-meta">' + esc(truncate(r.error, 160)) + '</div>' : '') +
    '</div><div class="feed-time">' + esc(fmtTime(r.started_at || r.finished_at)) + '</div></div>';
}

function renderDashFeeds() {
  const ch = $('#dash-changes');
  if (ch) {
    const items = state.dash.changes || [];
    ch.innerHTML = items.length ? items.slice(0, 8).map(changeFeedItem).join('') : '<div class="feed-empty">' + esc(t('dash.noChanges')) + '</div>';
  }
  const rn = $('#dash-runs');
  if (rn) {
    const runs = state.dash.runs || [];
    rn.innerHTML = runs.length ? runs.slice(0, 6).map(runFeedItem).join('') : '<div class="feed-empty">' + esc(t('dash.noRuns')) + '</div>';
  }
}

function renderDashboard() {
  const v = $('#view');
  if (!v) return;
  v.innerHTML =
    '<div class="page-head"><div>' +
      '<h1 class="page-title">' + esc(t('title.dashboard')) + '</h1>' +
      '<div class="page-sub">' + esc(t('dash.sub')) + '</div>' +
    '</div><div class="page-actions">' +
      '<button type="button" class="btn primary" data-act="sync-now" data-sync-now>' + syncNowInner() + '</button>' +
      '<button type="button" class="btn" data-act="nav" data-route="registry">' + esc(t('dash.openRegistry')) + '</button>' +
      '<button type="button" class="btn" data-act="rel-add">' + esc(t('dash.addRelated')) + '</button>' +
    '</div></div>' +
    '<div id="dash-stats" class="stat-grid"></div>' +
    '<div id="dash-empty"></div>' +
    '<div class="dash-grid">' +
      '<div class="dash-stack">' +
        '<div class="card" id="dash-sync-card"></div>' +
        '<div class="card">' +
          '<div class="card-head"><div><h3 class="card-title">' + esc(t('dash.recentChanges')) + '</h3><div class="card-sub">' + esc(t('dash.recentChangesSub')) + '</div></div>' +
          '<a class="btn ghost sm" href="#/history?tab=changes">' + esc(t('dash.allChanges')) + '</a></div>' +
          '<div id="dash-changes" class="feed-list"><div class="feed-empty">' + esc(t('common.loading')) + '</div></div>' +
        '</div>' +
        '<div class="card">' +
          '<div class="card-head"><div><h3 class="card-title">' + esc(t('dash.recentRuns')) + '</h3></div>' +
          '<a class="btn ghost sm" href="#/history?tab=runs">' + esc(t('dash.allRuns')) + '</a></div>' +
          '<div id="dash-runs" class="feed-list"><div class="feed-empty">' + esc(t('common.loading')) + '</div></div>' +
        '</div>' +
      '</div>' +
      '<div class="dash-stack">' +
        '<div class="card">' +
          '<div class="card-head"><h3 class="card-title">' + esc(t('dash.sourcesTitle')) + '</h3>' +
          '<div class="row-wrap"><button type="button" class="btn sm" data-act="sources-open">' + esc(t('dash.manageSources')) + '</button></div></div>' +
          '<div id="dash-sources-body" class="src-rows"><div class="feed-empty">' + esc(t('common.loading')) + '</div></div>' +
        '</div>' +
        '<div class="card">' +
          '<div class="card-head"><h3 class="card-title">' + esc(t('dash.autoTitle')) + '</h3></div>' +
          '<div id="dash-auto"></div>' +
        '</div>' +
      '</div>' +
    '</div>';
  renderDashStats();
  const de = $('#dash-empty'); if (de) de.innerHTML = dashEmptyHtml();
  renderDashFeeds();
  paintSync();
}

async function loadDashExtras() {
  loadSources();
  loadHealth();
  try {
    const r = await api('/api/registry?size=1&page=1');
    applyRegistryMeta(r);
  } catch (e) {
    state.registry.error = e;
  }
  try {
    const h = await api('/api/registry/history?limit=8&offset=0');
    state.dash.changes = h.changes || [];
  } catch (e) { state.dash.changes = []; }
  try {
    const rr = await api('/api/sync/runs?limit=6&offset=0');
    state.dash.runs = rr.runs || [];
  } catch (e) { state.dash.runs = []; }
  state.dash.loaded = true;
  if (state.route !== 'dashboard') return;
  renderDashStats();
  const de = $('#dash-empty'); if (de) de.innerHTML = dashEmptyHtml();
  renderDashFeeds();
  paintSync();
}

// ===========================================================================
// Registry data & table
// ===========================================================================
function applyRegistryMeta(r) {
  const reg = state.registry;
  if (r.stats) reg.stats = Object.assign({ total: 0, new_today: 0, updated_today: 0, missing: 0, last_sync_at: null }, r.stats);
  if (Array.isArray(r.sources)) reg.sources = r.sources;
  if (r.sync_active !== undefined) reg.syncActive = !!r.sync_active;
  if (r.seed_available !== undefined) reg.seedAvailable = !!r.seed_available;
  if (r.sync && r.sync.status === 'running' && (!state.syncJob || state.syncJob.id !== r.sync.id)) {
    adoptSync(r.sync);
  }
  if (reg.stats.last_sync_at && state.health) state.health.last_sync_at = reg.stats.last_sync_at;
}

function applyRegistryData(r) {
  const reg = state.registry;
  applyRegistryMeta(r);
  reg.persons = Array.isArray(r.persons) ? r.persons : [];
  reg.total = Number(r.total !== undefined ? r.total : reg.persons.length) || 0;
  reg.page = Number(r.page) || 1;
  reg.size = Number(r.size) || reg.size || 50;
  reg.filtered = !!r.filtered;
  reg.loaded = true;
  reg.error = null;
}

function regQueryParams() {
  const r = state.registry;
  const p = new URLSearchParams();
  if (String(r.q || '').trim()) p.set('q', String(r.q).trim());
  if (r.category) p.set('category', r.category);
  if (r.status) p.set('status', r.status);
  if (r.source) p.set('source', r.source);
  if (r.dateRange) p.set('date', r.dateRange);
  if (r.sort && r.sort.key) { p.set('sort', r.sort.key); p.set('dir', r.sort.dir === -1 ? 'desc' : 'asc'); }
  p.set('page', String(r.page || 1));
  p.set('size', String(r.size || 50));
  return p.toString();
}

function regFilterPayload() {
  const r = state.registry;
  return {
    q: String(r.q || '').trim(),
    category: r.category || '',
    status: r.status || '',
    source: r.source || '',
    date: r.dateRange || '',
    sort: (r.sort && r.sort.key) || '',
    dir: (r.sort && r.sort.dir === -1) ? 'desc' : 'asc',
    tz: new Date().getTimezoneOffset(),
  };
}

let regFetchToken = 0;
async function fetchRegistry(silent) {
  const reg = state.registry;
  const token = ++regFetchToken;
  reg.loading = true;
  reg.error = null;
  if (state.route === 'registry') renderRegTable();
  try {
    const r = await api('/api/registry?' + regQueryParams());
    if (token !== regFetchToken) return;
    applyRegistryData(r);
  } catch (e) {
    if (token !== regFetchToken) return;
    reg.error = e;
    if (!silent) toast(localizeError(e), 'err');
  }
  if (token !== regFetchToken) return;
  reg.loading = false;
  refreshRegistryViews();
}

function refreshRegistryViews() {
  if (state.route === 'registry') {
    if ($('#reg-stats')) renderRegStats();
    if ($('#reg-source-slot')) renderRegSourceSelect();
    if ($('#reg-table-wrap')) { renderRegTable(); renderRegSelBar(); }
  } else if (state.route === 'dashboard') {
    renderDashStats();
    const de = $('#dash-empty'); if (de) de.innerHTML = dashEmptyHtml();
  }
  paintSync();
}

function regFiltersActive() {
  const r = state.registry;
  return !!(String(r.q || '').trim() || r.category || r.status || r.source || r.dateRange);
}

// Selection lives outside the rendered page: either an explicit id set or
// "all records matching the current filter" minus a set of unchecked ids.
function regSelectedCount() {
  const r = state.registry;
  const sel = r.selection;
  if (sel.all) return Math.max(0, (r.total || 0) - sel.excluded.size);
  return sel.ids.size;
}
function regIsSelected(id) {
  const sel = state.registry.selection;
  return sel.all ? !sel.excluded.has(Number(id)) : sel.ids.has(Number(id));
}
function regClearSelectionLocal() {
  const sel = state.registry.selection;
  sel.all = false; sel.ids.clear(); sel.excluded.clear();
}
function regSelectionPayload(scope) {
  const sel = state.registry.selection;
  const out = { scope: scope === 'selected' ? 'selected' : 'all', select_all: false, ids: [] };
  if (out.scope === 'selected') {
    if (sel.all) { out.select_all = true; out.ids = Array.from(sel.excluded); }
    else out.ids = Array.from(sel.ids);
  }
  return out;
}
// Called when a filter/search changes: selection belongs to the active filter.
function regFiltersChanged() {
  const r = state.registry;
  r.page = 1;
  regClearSelectionLocal();
  fetchRegistry(true);
}

function regSelectHtml(id, options, current) {
  return '<select class="select" id="' + id + '">' + options.map(o =>
    '<option value="' + esc(o[0]) + '"' + (o[0] === current ? ' selected' : '') + '>' + esc(t(o[1])) + '</option>'
  ).join('') + '</select>';
}

// Source filter options: every configured source (including read-only
// snapshot sources), labelled in the current UI language.
function renderRegSourceSelect() {
  const slot = $('#reg-source-slot');
  if (!slot) return;
  const r = state.registry;
  const list = registrySources();
  if (r.source && list.length && !list.some(s => s.id === r.source)) r.source = '';
  const opts = ['<option value="">' + esc(t('reg.allSources')) + '</option>'];
  for (const s of list) {
    if (!s || !s.id) continue;
    opts.push('<option value="' + esc(s.id) + '"' + (s.id === r.source ? ' selected' : '') + '>' + esc(sourceDisplayName(s) || s.id) + '</option>');
  }
  slot.innerHTML = '<select class="select" id="reg-source" aria-label="' + esc(t('reg.fSource')) + '">' + opts.join('') + '</select>';
}

function renderRegistry() {
  const v = $('#view');
  if (!v) return;
  const r = state.registry;
  const catOpts = [['', 'reg.allCats']].concat(REG_CATS.map(c => [c, CAT_KEYS[c] || c]));
  const statusOpts = [['', 'reg.allStatuses']].concat(REG_STATUSES.map(s => [s, STATUS_KEYS[s] || s]));
  const dateOpts = [['', 'reg.fDateAll'], ['24', 'reg.fDate24'], ['7', 'reg.fDate7'], ['30', 'reg.fDate30']];
  v.innerHTML =
    '<div class="page-head"><div>' +
      '<h1 class="page-title">' + esc(t('title.registry')) + '</h1>' +
      '<div class="page-sub">' + esc(t('reg.sub')) + '</div>' +
    '</div><div class="page-actions">' +
      '<button type="button" class="btn" data-act="url-open">' + esc(t('reg.syncUrl')) + '</button>' +
      '<button type="button" class="btn primary" data-act="sync-now" data-sync-now>' + syncNowInner() + '</button>' +
      '<button type="button" class="btn" data-act="export-open">' + esc(t('reg.export')) + '</button>' +
      '<button type="button" class="btn" data-act="sources-open">' + esc(t('reg.sources')) + '</button>' +
    '</div></div>' +
    '<div id="reg-sync-strip" class="hidden"></div>' +
    '<div id="reg-stats" class="stat-grid cols-3"></div>' +
    '<div class="card">' +
      '<div class="reg-toolbar">' +
        '<input type="search" class="input reg-search" id="reg-search" placeholder="' + esc(t('reg.searchPh')) + '" aria-label="' + esc(t('reg.searchPh')) + '" value="' + esc(r.q || '') + '" autocomplete="off" spellcheck="false">' +
        regSelectHtml('reg-cat', catOpts, r.category || '') +
        regSelectHtml('reg-status', statusOpts, r.status || '') +
        '<span id="reg-source-slot"></span>' +
        regSelectHtml('reg-date', dateOpts, r.dateRange || '') +
        '<button type="button" class="btn ghost sm" id="reg-reset" data-act="reg-reset">' + esc(t('reg.reset')) + '</button>' +
      '</div>' +
      '<div id="reg-table-wrap" class="reg-table-wrap"></div>' +
      '<div id="reg-pager"></div>' +
      '<div id="reg-sel-bar" class="selection-bar"></div>' +
    '</div>';
  renderRegStats();
  renderRegSourceSelect();
  renderRegTable();
  renderRegSelBar();
  paintSync();
}

function renderRegStats() {
  const el = $('#reg-stats');
  if (!el) return;
  const st = state.registry.stats || {};
  const last = lastSyncAt();
  el.innerHTML =
    '<div class="stat-card accent"><div class="stat-label">' + esc(t('reg.counterTotal')) + '</div>' +
      '<div class="stat-value">' + esc(st.total || 0) + '</div>' +
      '<div class="stat-sub">' + esc(t('reg.lastSync', { time: last ? fmtTime(last) : t('dash.neverSynced') })) + '</div></div>' +
    '<div class="stat-card ok"><div class="stat-label">' + esc(t('reg.counterNew')) + '</div>' +
      '<div class="stat-value">' + esc(st.new_today || 0) + '</div>' +
      '<div class="stat-sub">' + esc(t('dash.statNewSub')) + '</div></div>' +
    '<div class="stat-card warn"><div class="stat-label">' + esc(t('reg.counterUpdated')) + '</div>' +
      '<div class="stat-value">' + esc(st.updated_today || 0) + '</div>' +
      '<div class="stat-sub">' + esc(t('dash.statUpdatedSub')) + '</div></div>';
}

function sortTh(key, label, cls) {
  const s = state.registry.sort || {};
  const active = s.key === key;
  const arrow = active ? (s.dir === 1 ? ' ▲' : ' ▼') : '';
  return '<th class="sortable' + (cls ? ' ' + cls : '') + '" data-act="reg-sort" data-key="' + esc(key) + '"' +
    (active ? ' aria-sort="' + (s.dir === 1 ? 'ascending' : 'descending') + '"' : '') + '>' + esc(label) + arrow + '</th>';
}

function regRowHtml(p) {
  const sel = regIsSelected(p.id);
  const idSubBits = [];
  if (p.ipn) idSubBits.push(t('field.ipn') + ' ' + p.ipn);
  if (p.dob) idSubBits.push(p.dob);
  const posSub = (p.positions_count || 0) > 1 ? '<div class="cell-sub">+' + (p.positions_count - 1) + '</div>' : '';
  const rels = p.related_names || [];
  const relCell = rels.length
    ? '<span title="' + esc(rels.join('\n')) + '">' + esc(rels[0]) + '</span>' + (rels.length > 1 ? '<div class="cell-sub">+' + (rels.length - 1) + '</div>' : '')
    : '—';
  const srcNm = sourceName(p.source_id);
  const missSub = (p.status === 'missing' && p.missing_since) ? '<div class="cell-sub">' + esc(fmtDate(p.missing_since)) + '</div>' : '';
  return '<tr class="clickable-row' + (sel ? ' selected' : '') + (p.status === 'missing' ? ' missing-row' : '') + '" data-person-id="' + esc(p.id) + '">' +
    '<td class="col-check"><input type="checkbox" data-reg-check="' + esc(p.id) + '" aria-label="' + esc(t('reg.selectRow')) + '"' + (sel ? ' checked' : '') + '></td>' +
    '<td class="cell-code">' + esc(p.code || '') + '</td>' +
    '<td class="cell-pib">' + esc(p.pib || '') + (idSubBits.length ? '<div class="cell-sub">' + esc(idSubBits.join(' · ')) + '</div>' : '') + '</td>' +
    '<td>' + categoryBadge(p.category) + '</td>' +
    '<td class="cell-rel">' + relCell + '</td>' +
    '<td class="cell-pos">' + (p.position ? esc(p.position) : '—') + posSub + '</td>' +
    '<td class="cell-org">' + (p.organization ? esc(p.organization) : '—') + '</td>' +
    '<td class="cell-country">' + (p.country ? esc(p.country) : '—') + '</td>' +
    '<td class="cell-date" title="' + esc(fmtTime(p.first_seen)) + '">' + esc(fmtDate(p.first_seen) || '—') + '</td>' +
    '<td class="cell-date" title="' + esc(fmtTime(p.last_checked)) + '">' + esc(fmtDate(p.last_checked) || '—') + '</td>' +
    '<td class="cell-status">' + statusBadge(p.status) + missSub + '</td>' +
    '<td class="cell-source" title="' + esc(srcNm) + '">' + esc(truncate(srcNm, 22)) + '</td>' +
    '</tr>';
}

function renderRegPager() {
  const pg = $('#reg-pager');
  if (!pg) return;
  const r = state.registry;
  const list = r.persons || [];
  if (!r.loaded || !r.total || !list.length) { pg.innerHTML = ''; return; }
  const pages = Math.max(1, Math.ceil(r.total / r.size));
  const page = Math.min(pages, Math.max(1, r.page || 1));
  const from = (page - 1) * r.size + 1;
  const to = Math.min(page * r.size, r.total);
  pg.innerHTML = '<div class="pager">' +
    '<span>' + esc(t('reg.range', { from: from, to: to, total: r.total })) + ' · ' + esc(t('hist.pageOf', { page: page, pages: pages })) + '</span>' +
    '<div class="pager-btns">' +
      '<button type="button" class="btn sm" data-act="reg-page" data-page="' + Math.max(1, page - 1) + '"' + (page <= 1 ? ' disabled' : '') + '>' + esc(t('hist.prev')) + '</button>' +
      '<button type="button" class="btn sm" data-act="reg-page" data-page="' + Math.min(pages, page + 1) + '"' + (page >= pages ? ' disabled' : '') + '>' + esc(t('hist.next')) + '</button>' +
    '</div></div>';
}

function renderRegTable() {
  const wrap = $('#reg-table-wrap');
  if (!wrap) return;
  const pg = $('#reg-pager'); if (pg) pg.innerHTML = '';
  const r = state.registry;
  const stats = r.stats || {};
  if (!r.loaded && r.loading) {
    wrap.className = 'reg-table-wrap';
    wrap.innerHTML = '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>';
    return;
  }
  if (!r.loaded && r.error) {
    wrap.className = 'reg-table-wrap';
    wrap.innerHTML = '<div class="empty-state compact">' +
      '<h2 class="empty-title">' + esc(t('common.loadError', { msg: localizeError(r.error) })) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn primary" data-act="reg-reload">' + esc(t('common.refresh')) + '</button></div></div>';
    return;
  }
  if (!r.loaded) { wrap.className = 'reg-table-wrap'; wrap.innerHTML = ''; return; }
  if (!(stats.total > 0) && !regFiltersActive()) {
    const enabled = hasEnabledSource();
    const hasSeed = !!r.seedAvailable;
    wrap.className = 'reg-table-wrap';
    wrap.innerHTML = '<div class="empty-state">' +
      '<h2 class="empty-title">' + esc(t('reg.nothing')) + '</h2>' +
      '<p class="empty-text">' + esc(hasSeed ? t('reg.nothingSubSeed') : (enabled ? t('reg.nothingSub') : t('reg.emptyNoSources'))) + '</p>' +
      '<div class="empty-actions">' +
      (hasSeed ? '<button type="button" class="btn primary" data-act="reg-load-seed" data-load-seed>' + esc(t('reg.loadSeed')) + '</button>' : '') +
      (enabled && !syncRunning() ? '<button type="button" class="btn' + (hasSeed ? '' : ' primary') + '" data-act="sync-now" data-sync-now>' + syncNowInner() + '</button>' : '') +
      '<button type="button" class="btn" data-act="sources-open">' + esc(t('dash.manageSources')) + '</button>' +
      '</div></div>';
    return;
  }
  const list = r.persons || [];
  if (!r.total || !list.length) {
    wrap.className = 'reg-table-wrap';
    wrap.innerHTML = '<div class="empty-state">' +
      '<h2 class="empty-title">' + esc(t('reg.noMatch')) + '</h2>' +
      '<p class="empty-text">' + esc(t('reg.noMatchSub')) + '</p>' +
      '<div class="empty-actions"><button type="button" class="btn" data-act="reg-reset">' + esc(t('reg.reset')) + '</button></div>' +
      '</div>';
    return;
  }
  const head = '<tr>' +
    '<th class="col-check"><input type="checkbox" id="reg-check-all" aria-label="' + esc(t('reg.selectAll')) + '" title="' + esc(t('reg.selectAllTitle', { n: r.total })) + '"></th>' +
    sortTh('code', t('reg.colId')) +
    sortTh('pib', t('reg.colPib')) +
    sortTh('category', t('reg.colCat')) +
    '<th class="col-related">' + esc(t('reg.colRelated')) + '</th>' +
    sortTh('position', t('reg.colPos')) +
    sortTh('organization', t('reg.colOrg')) +
    sortTh('country', t('reg.colCountry')) +
    sortTh('first_seen', t('reg.colFirst')) +
    sortTh('last_checked', t('reg.colUpdated')) +
    sortTh('status', t('reg.colStatus')) +
    sortTh('source', t('reg.colSource')) +
    '</tr>';
  const errNote = r.error ? '<div class="reg-summary"><span class="reg-err">' + esc(t('common.loadError', { msg: localizeError(r.error) })) + '</span></div>' : '';
  wrap.className = 'reg-table-wrap' + (r.loading ? ' is-loading' : '');
  wrap.innerHTML = errNote + '<table class="reg-table"><thead>' + head + '</thead><tbody>' + list.map(regRowHtml).join('') + '</tbody></table>';
  renderRegPager();
  syncCheckAll();
}

function syncCheckAll() {
  const ca = $('#reg-check-all');
  if (!ca) return;
  const r = state.registry;
  const total = r.total || 0;
  const n = regSelectedCount();
  ca.checked = total > 0 && n >= total;
  ca.indeterminate = n > 0 && n < total;
  ca.disabled = total === 0;
}

function renderRegSelBar() {
  const bar = $('#reg-sel-bar');
  if (!bar) return;
  const selN = regSelectedCount();
  if (!selN) {
    bar.className = 'selection-bar';
    bar.innerHTML = '<span class="sel-info">' + esc(t('reg.selHint')) + '</span>';
    return;
  }
  bar.className = 'selection-bar has-sel';
  bar.innerHTML = '<span class="sel-info"><b>' + esc(t('reg.selected', { n: selN })) + '</b></span>' +
    '<div class="sel-actions">' +
      '<button type="button" class="btn sm" data-act="reg-copy-selected">' + esc(t('reg.copySelected')) + '</button>' +
      '<button type="button" class="btn sm primary" data-act="reg-export-selected">' + esc(t('reg.exportSelected')) + '</button>' +
      '<button type="button" class="btn sm ghost" data-act="reg-clear-sel">' + esc(t('reg.clearSel')) + '</button>' +
    '</div>';
}

function regSetCheckbox(id, checked) {
  const key = Number(id);
  const sel = state.registry.selection;
  if (sel.all) {
    if (checked) sel.excluded.delete(key);
    else sel.excluded.add(key);
  } else {
    if (checked) sel.ids.add(key);
    else sel.ids.delete(key);
  }
  const input = document.querySelector('[data-reg-check="' + String(id) + '"]');
  if (input) {
    const tr = input.closest('tr');
    if (tr) tr.classList.toggle('selected', !!checked);
  }
  syncCheckAll();
  renderRegSelBar();
}

function regSelectAll(checked) {
  const r = state.registry;
  const sel = r.selection;
  sel.ids.clear();
  sel.excluded.clear();
  sel.all = !!checked && (r.total || 0) > 0;
  renderRegTable();
  renderRegSelBar();
}

function regClearSelection() {
  regClearSelectionLocal();
  renderRegTable();
  renderRegSelBar();
}

function regResetFilters() {
  const r = state.registry;
  r.q = ''; r.category = ''; r.status = ''; r.source = ''; r.dateRange = '';
  const q = $('#reg-search'); if (q) q.value = '';
  const c = $('#reg-cat'); if (c) c.value = '';
  const s = $('#reg-status'); if (s) s.value = '';
  const src = $('#reg-source'); if (src) src.value = '';
  const d = $('#reg-date'); if (d) d.value = '';
  regFiltersChanged();
}

function regToggleSort(key) {
  const s = state.registry.sort;
  if (!s || s.key !== key) state.registry.sort = { key: key, dir: 1 };
  else if (s.dir === 1) state.registry.sort = { key: key, dir: -1 };
  else state.registry.sort = { key: null, dir: 1 };
  state.registry.page = 1;
  fetchRegistry(true);
}

function regGoPage(page) {
  const r = state.registry;
  const pages = Math.max(1, Math.ceil((r.total || 0) / (r.size || 50)));
  const next = Math.min(pages, Math.max(1, Number(page) || 1));
  if (next === (r.page || 1)) return;
  r.page = next;
  fetchRegistry(true);
}

// ---- export table ----------------------------------------------------------
// Labels are built server-side and are always Ukrainian, regardless of the UI
// language. The width is dynamic (split positions / related-person columns).
// Rows are built server-side from the active filter/sort and selection, so the
// client never needs the full (unpaged) registry in memory.
function regExportRequestBody(scope) {
  const payload = regSelectionPayload(scope);
  payload.filter = regFilterPayload();
  return payload;
}

async function fetchExportTable(scope) {
  const r = await api('/api/registry/rows', { method: 'POST', body: regExportRequestBody(scope) });
  return { labels: r.labels || [], rows: r.rows || [] };
}

function exportBaseName(scope) {
  if (scope === 'selected') return 'registry-selected';
  if (regFiltersActive()) return 'registry-filtered';
  return 'registry';
}

async function copyRegistrySelected() {
  if (!regSelectedCount()) { toast(t('export.copyEmpty'), 'err'); return; }
  let tbl;
  try { tbl = await fetchExportTable('selected'); } catch (e) { toast(localizeError(e), 'err'); return; }
  if (!tbl.rows.length) { toast(t('export.copyEmpty'), 'err'); return; }
  const text = buildClip('plain', tbl);
  const ok = await copyText(text);
  if (ok) toast(t('export.copied', { n: tbl.rows.length }), 'ok');
}

// ===========================================================================
// Person card slide-over
// ===========================================================================
function openPerson(id) {
  if (id === null || id === undefined || id === '') return;
  state.person.open = true;
  state.person.id = id;
  state.person.data = null;
  state.person.error = null;
  state.person.loading = true;
  state.person.changesShown = 20;
  safeStore(LS_LAST_PEP, String(id));
  const bd = $('#person-backdrop'), pn = $('#person-panel');
  if (bd) bd.classList.remove('hidden');
  if (pn) pn.classList.remove('hidden');
  renderPersonPanel();
  loadPerson(id, false);
}

function closePerson(force) {
  state.person.open = false;
  state.person.id = null;
  state.person.data = null;
  state.person.error = null;
  state.person.loading = false;
  const bd = $('#person-backdrop'), pn = $('#person-panel');
  if (bd) bd.classList.add('hidden');
  if (pn) pn.classList.add('hidden');
}

async function loadPerson(id, silent) {
  if (!state.person.open || String(state.person.id) !== String(id)) return;
  if (!silent) state.person.loading = true;
  try {
    const r = await api('/api/registry/' + encodeURIComponent(id));
    if (!state.person.open || String(state.person.id) !== String(id)) return;
    state.person.data = r.person || null;
    state.person.error = state.person.data ? null : { message: t('person.notFound'), code: 'not_found' };
    state.person.loading = false;
  } catch (e) {
    if (!state.person.open || String(state.person.id) !== String(id)) return;
    state.person.loading = false;
    state.person.error = e;
  }
  if (state.person.open) renderPersonPanel();
}

function pField(label, valueHtml, empty) {
  return '<div class="p-field"><div class="p-field-k">' + esc(label) + '</div>' +
    '<div class="p-field-v' + (empty ? ' empty' : '') + '">' + (empty ? '—' : valueHtml) + '</div></div>';
}
function pDate(label, ms) {
  return '<div class="p-date"><div class="p-date-k">' + esc(label) + '</div>' +
    '<div class="p-date-v' + (ms ? '' : ' empty') + '">' + (ms ? esc(fmtTime(ms)) : '—') + '</div></div>';
}

function pChangeRow(c) {
  let val = '';
  if (c.action === 'updated' && c.field) {
    val = '<div class="p-chg-val">' + esc(fieldLabel(c.field)) + ': ' +
      (c.old_value ? '<span class="cell-val-old">' + esc(c.old_value) + '</span>' : '—') +
      '<span class="cell-val-arrow">→</span>' +
      (c.new_value ? '<span class="cell-val-new">' + esc(c.new_value) + '</span>' : '—') + '</div>';
  } else if (c.action === 'position_added' && c.new_value) {
    val = '<div class="p-chg-val new">' + esc(c.new_value) + '</div>';
  } else if (c.action === 'position_removed' && c.old_value) {
    val = '<div class="p-chg-val old">' + esc(c.old_value) + '</div>';
  }
  return '<div class="p-chg"><span class="p-chg-dot a-' + esc(c.action || '') + '"></span>' +
    '<div class="p-chg-main"><div class="p-chg-head">' +
    '<span class="badge soft-accent">' + esc(actionLabel(c.action)) + '</span>' +
    (c.run_id ? '<button type="button" class="link run-link" data-act="open-run" data-run-id="' + esc(c.run_id) + '">#' + esc(c.run_id) + '</button>' : '') +
    '</div>' + val +
    '<div class="p-chg-sub">' + esc(sourceName(c.source_id)) + '</div></div>' +
    '<div class="p-chg-time">' + esc(fmtTime(c.at)) + '</div></div>';
}

function relatedItemHtml(it, compact) {
  const link = it.source_url
    ? '<a href="' + esc(it.source_url) + '" target="_blank" rel="noopener noreferrer" title="' + esc(it.source_url) + '">' + esc(truncate(hostOf(it.source_url) || it.source_url, compact ? 34 : 48)) + ' ↗</a>'
    : '';
  const meta = [];
  if (it.note) meta.push(esc(it.note));
  if (link) meta.push(link);
  return '<div class="p-item">' +
    '<div class="p-item-main"><div class="p-item-title">' + esc(it.name || '') + ' ' + kindBadge(it.kind) +
    (it.relation ? ' <span class="badge soft-muted">' + esc(it.relation) + '</span>' : '') +
    (compact ? '' : ' <span class="p-code">' + esc(it.code || '') + '</span>') +
    '</div>' +
    (compact && it.person_pib ? '<div class="p-item-meta">' + esc(it.person_pib) + '</div>' : '') +
    (meta.length ? '<div class="p-item-meta">' + meta.join(' · ') + '</div>' : '') +
    '</div>' +
    '<div class="p-item-side">' +
    '<button type="button" class="btn sm" data-act="rel-edit" data-id="' + esc(it.id) + '" title="' + esc(t('common.edit')) + '">' + esc(t('common.edit')) + '</button>' +
    '<button type="button" class="btn sm ghost" data-act="rel-delete" data-id="' + esc(it.id) + '" data-name="' + esc(it.name || '') + '" title="' + esc(t('common.delete')) + '">' + esc(t('common.delete')) + '</button>' +
    '</div></div>';
}

function hasStr(key) { return Object.prototype.hasOwnProperty.call(STR, key); }

// ---- position info cards: role / institution context ----------------------
function roleInfoKey(title) {
  const s = norm(title);
  if (!s) return '';
  if (s.includes('заступник')) return 'role.deputy';
  if (s.includes('голова правління') || s.includes('голова наглядової ради') || s.includes('голова ради')) return 'role.boardHead';
  if (/^голова(\s|,|$)/.test(s)) return 'role.head';
  if (s.includes('керівник') || s.includes('керуючий')) return 'role.leader';
  if (s.includes('директор')) return 'role.director';
  if (s.includes('президент')) return 'role.president';
  if (/^суддя(\s|,|$)/.test(s)) return 'role.judge';
  if (s.includes('прокурор')) return 'role.prosecutor';
  if (s.includes('міністр')) return 'role.minister';
  if (s.includes('депутат')) return 'role.mp';
  if (s.includes('секретар')) return 'role.secretary';
  if (s.includes('радник')) return 'role.advisor';
  if (s.includes('помічник')) return 'role.assistant';
  if (s.includes('уповноважений')) return 'role.authorized';
  if (s.includes('представник')) return 'role.representative';
  if (s.includes('начальник') || s.includes('завідувач')) return 'role.manager';
  if (s.includes('член')) return 'role.member';
  return '';
}

function instInfoKey(org) {
  const s = norm(org);
  if (!s) return '';
  if (s.includes('національний банк україни') || s === 'нбу') return 'inst.nbu';
  if (s.startsWith('верховна рада україни')) return 'inst.vru';
  if (s.startsWith('кабінет міністрів україни')) return 'inst.kmu';
  if (s.startsWith('офіс президента україни')) return 'inst.opu';
  if (s.startsWith('рада національної безпеки і оборони')) return 'inst.rnbo';
  if (s.includes('запобігання корупції') || /\bназк\b/.test(s)) return 'inst.nazk';
  if (s.startsWith('служба безпеки україни') || /\bсбу\b/.test(s)) return 'inst.sbu';
  if (s.startsWith('національне антикорупційне бюро') || /\bнабу\b/.test(s)) return 'inst.nabu';
  if (s.includes('спеціалізована антикорупційна прокуратура') || /\bсап\b/.test(s)) return 'inst.sap';
  if (s.startsWith('державне бюро розслідувань') || /\bдбр\b/.test(s)) return 'inst.dbr';
  if (s.startsWith('вища рада правосуддя') || /\bврп\b/.test(s)) return 'inst.vrp';
  if (s.startsWith('вища кваліфікаційна комісія суддів')) return 'inst.vkks';
  if (s.startsWith('конституційний суд') || /\bксу\b/.test(s)) return 'inst.ksu';
  if (s.startsWith('верховний суд')) return 'inst.supremeCourt';
  if (s.startsWith('рахункова палата')) return 'inst.auditChamber';
  if (s.includes('національна поліція') || /^поліція/.test(s)) return 'inst.police';
  if (s.startsWith('міністерство')) return 'inst.ministry';
  if (/(^|\s)суд(у|ом|и|ів)?(\s|$)/.test(s) || s.startsWith('суд ')) return 'inst.court';
  if (s.includes('прокуратура') || s.includes('генерального прокурора')) return 'inst.prosecution';
  if (s.includes('політична партія') || /(^|\s)партія(\s|$)/.test(s)) return 'inst.party';
  if (s.includes('державна адміністрація') || s.includes('обласна рада') || s.includes('міська рада') || s.includes('місцева рада')) return 'inst.localGov';
  if (s.includes('громадська організація') || /^го\s/.test(s) || s.includes('громадська спілка')) return 'inst.ngo';
  if (s.includes('благодійн')) return 'inst.charity';
  if (s.includes('акціонерне товариство') || /^(ат|пат|прат)\b/.test(s)) return 'inst.jsc';
  if (s.includes('товариство з обмеженою відповідальністю') || /^тов\b/.test(s)) return 'inst.llc';
  if (s.includes('державне підприємство') || s.includes('казенне підприємство') || /^дп\b/.test(s)) return 'inst.stateEnt';
  if (s.includes('університет')) return 'inst.university';
  if (s.includes('академія') || s.includes('інститут')) return 'inst.academy';
  if (s.includes('національне агентство')) return 'inst.agency';
  return '';
}

function fmtIsoDate(s) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(s || '').trim());
  return m ? m[3] + '.' + m[2] + '.' + m[1] : String(s || '').trim();
}

function posPeriodText(pos) {
  const s = pos.start_date ? fmtIsoDate(pos.start_date) : '';
  const e = pos.end_date ? fmtIsoDate(pos.end_date) : '';
  if (s && e) return s + ' – ' + e;
  if (s) return t('pos.since', { date: s });
  if (e) return t('pos.until', { date: e });
  return t('pos.periodUnknown');
}

function posDurationText(pos) {
  if (!pos.start_date) return '';
  const a = Date.parse(pos.start_date);
  const b = pos.end_date ? Date.parse(pos.end_date) : Date.now();
  if (!isFinite(a) || !isFinite(b) || b < a) return '';
  const d = new Date(a), e = new Date(b);
  let months = (e.getFullYear() - d.getFullYear()) * 12 + (e.getMonth() - d.getMonth());
  if (e.getDate() < d.getDate()) months -= 1;
  if (months < 0) months = 0;
  const y = Math.floor(months / 12), m = months % 12;
  if (y && m) return t('pos.durYM', { y: y, m: m });
  if (y) return t('pos.durY', { y: y });
  return t('pos.durM', { m: m });
}

function pickPrimaryPosition(positions) {
  const active = positions.filter(x => x.active);
  const pool = active.length ? active : positions;
  if (!pool.length) return null;
  const score = (p) => {
    const rk = roleInfoKey(p.title || p.full_title || '');
    if (rk === 'role.member') return 1;
    if (rk === 'role.deputy') return 2;
    if (rk === 'role.mp') return 2;
    if (rk) return 3;
    return 2;
  };
  let best = pool[0];
  for (const p of pool.slice(1)) {
    const sp = score(p), sb = score(best);
    if (sp > sb) best = p;
    else if (sp === sb && String(p.start_date || '') > String(best.start_date || '')) best = p;
  }
  return best;
}

function posHeroHtml(pos, fallbackOrg) {
  const full = pos.full_title || pos.title || '';
  if (!full) return '';
  const org = pos.organization || fallbackOrg || '';
  return '<div class="p-hero-role">' +
    '<div class="p-hero-role-title">' + esc(full) + '</div>' +
    (org ? '<div class="p-hero-role-org">' + esc(org) + (pos.active ? '' : ' · ' + esc(t('person.posArchived'))) + '</div>' : '') +
    '</div>';
}

function posCardHtml(pos) {
  const full = pos.full_title || pos.title || '—';
  const org = pos.organization || '';
  const roleKey = roleInfoKey(pos.title || full);
  const instKey = instInfoKey(org);
  const period = posPeriodText(pos);
  const dur = posDurationText(pos);
  const details = [];
  const rawLine = org ? ((pos.title || '') + '; ' + org) : (pos.title || '');
  if (rawLine) {
    details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.sourceTitle')) + '</div><div class="pos-detail-v">' + esc(rawLine) + '</div></div>');
  }
  if (org) {
    details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.org')) + '</div><div class="pos-detail-v">' + esc(org) +
      (pos.org_code ? ' <span class="p-code" title="' + esc(t('pos.code')) + '">' + esc(t('pos.codeShort', { code: pos.org_code })) + '</span>' : '') + '</div></div>');
  }
  details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.period')) + '</div><div class="pos-detail-v">' + esc(period) + (dur ? ' · ' + esc(dur) : '') + '</div></div>');
  if (roleKey) {
    details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.role')) + '</div><div class="pos-detail-v">' + esc(t(roleKey)) + '</div></div>');
  }
  if (instKey) {
    details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.inst')) + '</div><div class="pos-detail-v">' + esc(t(instKey)) + '</div></div>');
  }
  details.push('<div class="pos-detail-row"><div class="pos-detail-k">' + esc(t('pos.registryDates')) + '</div><div class="pos-detail-v">' +
    esc(t('person.posMeta', { first: fmtDate(pos.first_seen), last: fmtDate(pos.last_seen) })) + '</div></div>');
  const pid = esc(pos.id != null ? pos.id : '');
  return '<div class="p-item pos-card' + (pos.active ? '' : ' archived') + '" data-act="pos-toggle" data-pos-id="' + pid + '" role="button" tabindex="0" aria-expanded="false" title="' + esc(t('pos.hint')) + '">' +
    '<div class="pos-summary">' +
      '<div class="p-item-main">' +
        '<div class="p-item-title"><span class="pos-full-title">' + esc(full) + '</span> <span class="badge ' + (pos.active ? 'soft-ok' : 'soft-muted') + '">' + esc(pos.active ? t('person.posActive') : t('person.posArchived')) + '</span></div>' +
        (org ? '<div class="p-item-meta pos-org">' + esc(org) + '</div>' : '') +
        '<div class="p-item-meta pos-period">' + esc(period) + (dur ? ' · ' + esc(dur) : '') + '</div>' +
      '</div>' +
      '<div class="p-item-side"><span class="pos-more-btn" aria-hidden="true">' + esc(t('pos.more')) + ' ▾</span></div>' +
    '</div>' +
    '<div class="pos-details hidden">' + details.join('') + '</div>' +
  '</div>';
}

function togglePosCard(el) {
  const card = el && el.closest ? el.closest('.pos-card') : null;
  if (!card) return;
  const det = card.querySelector('.pos-details');
  if (!det) return;
  const open = det.classList.toggle('hidden') === false;
  card.classList.toggle('expanded', open);
  card.setAttribute('aria-expanded', open ? 'true' : 'false');
  const btn = card.querySelector('.pos-more-btn');
  if (btn) btn.textContent = (open ? t('pos.less') : t('pos.more')) + (open ? ' ▴' : ' ▾');
}

function whyInRegistryHtml(p) {
  const rows = [];
  if (p.category) {
    const ck = 'ctx.cat.' + p.category;
    rows.push('<div class="p-context-row"><div class="p-context-k">' + esc(t('person.category')) + '</div>' +
      '<div class="p-context-v">' + categoryBadge(p.category) + ' <span>' + esc(hasStr(ck) ? t(ck) : '') + '</span></div></div>');
  }
  const kk = p.snapshot_kind ? 'ctx.kind.' + p.snapshot_kind : '';
  if (kk && hasStr(kk)) {
    rows.push('<div class="p-context-row"><div class="p-context-k">' + esc(t('ctx.kindLabel')) + '</div><div class="p-context-v">' + esc(t(kk)) + '</div></div>');
  }
  if (p.snapshot_section) {
    const sk = 'ctx.section.' + p.snapshot_section;
    const num = p.snapshot_section !== '0' ? '<span class="p-code">' + esc(p.snapshot_section) + '.</span> ' : '';
    rows.push('<div class="p-context-row"><div class="p-context-k">' + esc(t('ctx.sectionLabel')) + '</div><div class="p-context-v">' + num +
      esc(hasStr(sk) ? t(sk) : t('ctx.sectionOther', { n: p.snapshot_section })) + '</div></div>');
  }
  if (!rows.length) return '';
  return '<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.why')) + '</span></h3><div class="p-context">' + rows.join('') + '</div></div>';
}

function relationItemHtml(r) {
  const name = r.name || r.raw || '—';
  const title = r.person_id
    ? '<button type="button" class="link" data-act="person-open-related" data-id="' + esc(r.person_id) + '" title="' + esc(t('person.openCard')) + '">' + esc(name) + '</button>'
    : '<span>' + esc(name) + '</span>';
  const meta = [];
  if (r.position) meta.push(esc(r.position));
  if (r.organization) meta.push(esc(r.organization));
  return '<div class="p-item"><div class="p-item-main">' +
    '<div class="p-item-title">' + title + '</div>' +
    (meta.length ? '<div class="p-item-meta">' + meta.join(' · ') + '</div>' : '') +
    '</div></div>';
}

function renderPersonHtml(p) {
  const out = [];
  const srcNm = sourceName(p.source_id, p.source_name || '') || t('person.sourceMissing');
  const positions = p.positions || [];
  const primary = pickPrimaryPosition(positions);
  out.push('<div class="p-hero">');
  out.push('<h2 class="p-name">' + esc(p.pib || '') + '</h2>');
  out.push('<div class="p-hero-meta"><span class="p-code">' + esc(p.code || '') + '</span>' + statusBadge(p.status) + categoryBadge(p.category) + '<span class="muted">' + esc(srcNm) + '</span></div>');
  if (primary) out.push(posHeroHtml(primary, p.organization));
  if (p.status === 'missing') out.push('<div class="p-banner">' + esc(t('person.missingBanner', { time: fmtTime(p.missing_since || p.last_checked) })) + '</div>');
  out.push('</div>');

  // summary
  const profileHtml = p.profile_url
    ? '<a href="' + esc(p.profile_url) + '" target="_blank" rel="noopener noreferrer">' + esc(truncate(p.profile_url, 64)) + ' ↗</a>'
    : '';
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.summary')) + '</span></h3><div class="p-summary">' +
    pField(t('person.category'), categoryBadge(p.category), !p.category) +
    pField(t('person.position'), esc(p.position || ''), !p.position) +
    pField(t('person.organization'), esc(p.organization || ''), !p.organization) +
    pField(t('person.country'), esc(p.country || ''), !p.country) +
    pField(t('person.ipn'), esc(p.ipn || ''), !p.ipn) +
    pField(t('person.dob'), esc(p.dob || ''), !p.dob) +
    pField(t('person.source'), esc(srcNm), !srcNm) +
    pField(t('person.profile'), profileHtml, !p.profile_url) +
    '</div></div>');

  // why this record exists (category, NACP person type and register section)
  out.push(whyInRegistryHtml(p));

  // dates
  out.push('<div class="p-date-strip">' +
    pDate(t('person.firstSeen'), p.first_seen) +
    pDate(t('person.lastUpdated'), p.last_updated) +
    pDate(t('person.lastChecked'), p.last_checked) +
    pDate(t('person.missingSince'), p.missing_since || 0) +
    '</div>');

  // positions: clickable information cards with full titles and expandable details
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.positions')) + '</span><span class="count">' + positions.length + '</span></h3>');
  if (positions.length) {
    out.push('<div class="p-list">' + positions.map(posCardHtml).join('') + '</div>');
  } else out.push('<div class="p-empty">' + esc(t('person.noPositions')) + '</div>');
  out.push('</div>');

  // related (snapshot "Особа пов’язана з:" block)
  const relations = p.relations || [];
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.relations')) + '</span><span class="count">' + relations.length + '</span></h3>');
  if (relations.length) out.push('<div class="p-list">' + relations.map(relationItemHtml).join('') + '</div>');
  else out.push('<div class="p-empty">' + esc(t('person.relationsNone')) + '</div>');
  out.push('</div>');

  // related (manual related persons & companies)
  const rel = p.related || [];
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.related')) + '</span><span class="count">' + rel.length + '</span></h3>');
  if (rel.length) out.push('<div class="p-list">' + rel.map(it => relatedItemHtml(it, true)).join('') + '</div>');
  else out.push('<div class="p-empty">' + esc(t('person.relatedNone')) + '</div>');
  out.push('</div>');

  // change journal
  const changes = p.changes || [];
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.changes')) + '</span><span class="count">' + changes.length + '</span></h3>');
  if (changes.length) {
    const shown = changes.slice(0, state.person.changesShown || 20);
    out.push('<div class="p-timeline">' + shown.map(pChangeRow).join('') + '</div>');
    if (changes.length > shown.length) {
      out.push('<div class="p-show-more"><button type="button" class="btn sm" data-act="person-more">' + esc(t('person.showMore', { n: changes.length - shown.length })) + '</button></div>');
    }
  } else out.push('<div class="p-empty">' + esc(t('person.changesNone')) + '</div>');
  out.push('</div>');

  // checks
  const checks = p.checks || [];
  out.push('<div class="p-section"><h3 class="p-section-title"><span>' + esc(t('person.checks')) + '</span><span class="count">' + checks.length + '</span></h3>');
  if (checks.length) {
    out.push('<div class="p-checks">' + checks.map(c =>
      '<div class="p-check"><span class="p-check-time">' + esc(fmtTime(c.checked_at)) + '</span>' +
      '<span class="badge trigger">' + esc(triggerLabel(c.trigger)) + '</span>' + statusBadge(c.run_status) +
      (c.run_id ? '<button type="button" class="link run-link" data-act="open-run" data-run-id="' + esc(c.run_id) + '">#' + esc(c.run_id) + '</button>' : '') +
      '</div>'
    ).join('') + '</div>');
  } else out.push('<div class="p-empty">' + esc(t('person.checksNone')) + '</div>');
  out.push('</div>');
  return out.join('');
}

function renderPersonPanel() {
  if (!state.person.open) return;
  const p = state.person;
  const titleEl = $('#person-head-title');
  const actionsEl = $('#person-head-actions');
  const body = $('#person-body');
  if (titleEl) titleEl.textContent = t('person.title') + (p.data && p.data.code ? ' · ' + p.data.code : '');
  if (actionsEl) {
    actionsEl.innerHTML = (p.data && !p.loading) ? '<button type="button" class="btn sm" data-act="rel-add" data-person-id="' + esc(p.data.id) + '">' + esc(t('person.addRelated')) + '</button>' : '';
  }
  if (!body) return;
  if (p.loading && !p.data) {
    body.innerHTML = '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>';
    return;
  }
  if (p.error && !p.data) {
    const notFound = p.error.code === 'not_found' || p.error.code === 'http_404' || p.error.status === 404;
    const msg = notFound ? t('person.notFound') : t('person.loadError', { msg: localizeError(p.error) });
    body.innerHTML = '<div class="empty-state">' +
      '<h2 class="empty-title">' + esc(msg) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn" data-act="person-retry">' + esc(t('common.refresh')) + '</button></div></div>';
    return;
  }
  if (!p.data) { body.innerHTML = ''; return; }
  body.innerHTML = renderPersonHtml(p.data);
}

// ===========================================================================
// Related persons page
// ===========================================================================
function renderRelated() {
  const v = $('#view');
  if (!v) return;
  const rel = state.rel;
  const kindOpts = [['', 'rel.allKinds'], ['person', 'kind.person'], ['company', 'kind.company']];
  v.innerHTML =
    '<div class="page-head"><div>' +
      '<h1 class="page-title">' + esc(t('title.related')) + '</h1>' +
      '<div class="page-sub">' + esc(t('rel.sub')) + '</div>' +
    '</div><div class="page-actions">' +
      '<button type="button" class="btn primary" data-act="rel-add">' + esc(t('rel.add')) + '</button>' +
    '</div></div>' +
    '<div class="card">' +
      '<div class="reg-toolbar">' +
        '<input type="search" class="input reg-search" id="rel-search" placeholder="' + esc(t('rel.searchPh')) + '" aria-label="' + esc(t('rel.searchPh')) + '" value="' + esc(rel.q || '') + '" autocomplete="off" spellcheck="false">' +
        '<select class="select" id="rel-kind">' + kindOpts.map(o => '<option value="' + esc(o[0]) + '"' + ((rel.kind || '') === o[0] ? ' selected' : '') + '>' + esc(t(o[1])) + '</option>').join('') + '</select>' +
      '</div>' +
      '<div id="rel-table-wrap" class="reg-table-wrap"></div>' +
    '</div>';
  renderRelTable();
}

function filteredRelated() {
  const rel = state.rel;
  let list = rel.items || [];
  if (rel.kind) list = list.filter(x => x.kind === rel.kind);
  const q = norm(rel.q);
  if (q) {
    const terms = q.split(/\s+/).filter(Boolean);
    list = list.filter(x => {
      const hay = norm([x.code, x.name, x.relation, x.note, x.source_url, x.person_pib, x.person_code].join(' '));
      return terms.every(tm => hay.indexOf(tm) >= 0);
    });
  }
  return list;
}

function renderRelTable() {
  const wrap = $('#rel-table-wrap');
  if (!wrap) return;
  const rel = state.rel;
  if (!rel.loaded && rel.loading) {
    wrap.innerHTML = '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>';
    return;
  }
  if (!rel.loaded && rel.error) {
    wrap.innerHTML = '<div class="empty-state compact">' +
      '<h2 class="empty-title">' + esc(t('common.loadError', { msg: localizeError(rel.error) })) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn primary" data-act="rel-reload">' + esc(t('common.refresh')) + '</button></div></div>';
    return;
  }
  const all = rel.items || [];
  if (!all.length) {
    wrap.innerHTML = '<div class="empty-state">' +
      '' +
      '<h2 class="empty-title">' + esc(t('rel.empty')) + '</h2>' +
      '<p class="empty-text">' + esc(t('rel.emptySub')) + '</p>' +
      '<div class="empty-actions"><button type="button" class="btn primary" data-act="rel-add">' + esc(t('rel.add')) + '</button></div>' +
      '</div>';
    return;
  }
  const list = filteredRelated();
  if (!list.length) {
    wrap.innerHTML = '<div class="empty-state">' +
      '<h2 class="empty-title">' + esc(t('rel.noMatch')) + '</h2></div>';
    return;
  }
  const rows = list.map(it => {
    const pep = it.person_id
      ? '<button type="button" class="link" data-person-id="' + esc(it.person_id) + '" title="' + esc(t('hist.openPerson')) + '">' + esc(it.person_pib || ('#' + it.person_id)) + '</button>' +
        (it.person_code ? '<div class="cell-sub">' + esc(it.person_code) + '</div>' : '')
      : '<span class="muted">—</span>';
    const src = it.source_url
      ? '<a href="' + esc(it.source_url) + '" target="_blank" rel="noopener noreferrer" title="' + esc(it.source_url) + '">' + esc(truncate(hostOf(it.source_url) || it.source_url, 28)) + ' ↗</a>'
      : '—';
    return '<tr>' +
      '<td class="cell-code">' + esc(it.code || '') + '</td>' +
      '<td class="cell-nowrap">' + kindBadge(it.kind) + '</td>' +
      '<td class="cell-name">' + esc(it.name || '') + '</td>' +
      '<td class="cell-relation">' + (it.relation ? esc(it.relation) : '—') + '</td>' +
      '<td class="cell-pep">' + pep + '</td>' +
      '<td class="cell-note">' + (it.note ? esc(it.note) : '—') + (it.source_url ? '<div class="cell-sub">' + src + '</div>' : '') + '</td>' +
      '<td class="cell-date" title="' + esc(fmtTime(it.updated_at)) + '">' + esc(fmtDate(it.updated_at)) + '</td>' +
      '<td class="cell-actions">' +
        '<button type="button" class="btn sm" data-act="rel-edit" data-id="' + esc(it.id) + '">' + esc(t('common.edit')) + '</button> ' +
        '<button type="button" class="btn sm danger" data-act="rel-delete" data-id="' + esc(it.id) + '" data-name="' + esc(it.name || '') + '">' + esc(t('common.delete')) + '</button>' +
      '</td></tr>';
  }).join('');
  wrap.innerHTML = '<table class="reg-table"><thead><tr>' +
    '<th>' + esc(t('rel.colId')) + '</th><th>' + esc(t('rel.colKind')) + '</th><th>' + esc(t('rel.colName')) + '</th>' +
    '<th>' + esc(t('rel.colRelation')) + '</th><th>' + esc(t('rel.colPep')) + '</th><th>' + esc(t('rel.colNote')) + '</th>' +
    '<th>' + esc(t('rel.colUpdated')) + '</th><th>' + esc(t('rel.colActions')) + '</th></tr></thead>' +
    '<tbody>' + rows + '</tbody></table>' +
    '<div class="reg-summary"><span>' + esc(t('rel.count', { n: list.length })) + '</span></div>';
}

let relLoadingPromise = null;
async function loadRelated(silent) {
  const rel = state.rel;
  if (rel.loading) return relLoadingPromise;
  rel.loading = true;
  if (!silent && state.route === 'related') renderRelTable();
  relLoadingPromise = (async () => {
    try {
      const r = await api('/api/related');
      rel.items = Array.isArray(r.related) ? r.related : [];
      rel.error = null;
      rel.loaded = true;
    } catch (e) {
      rel.error = e;
      if (!silent) toast(localizeError(e), 'err');
    }
    rel.loading = false;
    if (state.route === 'related') renderRelTable();
  })();
  return relLoadingPromise;
}

// ===========================================================================
// Related CRUD modal
// ===========================================================================
async function openRelatedModal(opts) {
  opts = opts || {};
  let m;
  if (opts.item) {
    const it = opts.item;
    m = { mode: 'edit', id: it.id, kind: it.kind || 'person', name: it.name || '', relation: it.relation || '', note: it.note || '', source_url: it.source_url || '', person_id: it.person_id ? String(it.person_id) : '', pepQuery: '', pepList: [], pepCurrent: null, pepSeq: 0, busy: false, error: null };
  } else {
    m = { mode: 'new', id: null, kind: 'person', name: '', relation: '', note: '', source_url: '', person_id: (opts.personId !== undefined && opts.personId !== null) ? String(opts.personId) : '', pepQuery: '', pepList: [], pepCurrent: null, pepSeq: 0, busy: false, error: null };
  }
  state.relModal = m;
  state.modal = { type: 'related' };
  renderModal();
  setTimeout(() => { const el = $('#rel-name'); if (el) el.focus(); }, 30);
  loadRelPepOptions('');
  const pid = m.person_id;
  if (pid) {
    api('/api/registry/' + encodeURIComponent(pid)).then(r => {
      if (state.relModal !== m || !r.person) return;
      m.pepCurrent = { id: r.person.id, pib: r.person.pib, code: r.person.code };
      const sel = $('#rel-pep');
      if (sel) sel.innerHTML = relPepOptionsHtml(m);
    }).catch(() => {});
  }
}

// The registry is paged server-side; the related-entry picker queries a small
// page of matches for the typed text instead of the whole registry.
async function loadRelPepOptions(q) {
  const m = state.relModal;
  if (!m) return;
  m.pepQuery = q || '';
  const seq = (m.pepSeq = (m.pepSeq || 0) + 1);
  const p = new URLSearchParams();
  p.set('size', '50');
  p.set('page', '1');
  if (String(q || '').trim()) p.set('q', String(q).trim());
  let list = [];
  try {
    const r = await api('/api/registry?' + p.toString());
    list = Array.isArray(r.persons) ? r.persons : [];
  } catch (e) { list = []; }
  if (state.relModal !== m || m.pepSeq !== seq) return;
  m.pepList = list.map(x => ({ id: x.id, pib: x.pib, code: x.code }));
  const sel = $('#rel-pep');
  if (sel) sel.innerHTML = relPepOptionsHtml(m);
}
const debouncedLoadRelPep = debounce(v => loadRelPepOptions(v), 220);

function relPepOptionsHtml(m) {
  const list = m.pepList || [];
  const selectedId = m.person_id ? String(m.person_id) : '';
  let selInList = false;
  const opts = ['<option value="">' + esc(t('rel.pepNone')) + '</option>'];
  if (selectedId) {
    const sp = list.find(p => String(p.id) === selectedId) || (m.pepCurrent && String(m.pepCurrent.id) === selectedId ? m.pepCurrent : null);
    if (sp && !list.some(p => String(p.id) === selectedId)) {
      opts.push('<option value="' + esc(sp.id) + '" selected>' + esc(truncate(sp.pib, 48) + ' · ' + (sp.code || '')) + '</option>');
      selInList = true;
    }
  }
  for (const p of list) {
    const sel = String(p.id) === selectedId;
    if (sel) selInList = true;
    opts.push('<option value="' + esc(p.id) + '"' + (sel ? ' selected' : '') + '>' + esc(truncate(p.pib, 48) + ' · ' + (p.code || '')) + '</option>');
  }
  if (!selInList) opts[0] = '<option value="" selected>' + esc(t('rel.pepNone')) + '</option>';
  return opts.join('');
}

function renderRelatedModalHtml() {
  const m = state.relModal;
  if (!m) return '';
  const title = m.mode === 'edit' ? t('rel.editTitle') : t('rel.newTitle');
  const selKind = (v) => (m.kind === v ? ' selected' : '');
  return '<div class="modal wide" role="dialog" aria-modal="true" aria-label="' + esc(title) + '">' +
    '<div class="modal-head"><h3 class="modal-title">' + esc(title) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('common.close')) + '" title="' + esc(t('common.close')) + '">✕</button></div>' +
    '<form id="rel-form" novalidate autocomplete="off"><div class="modal-body">' +
      '<div id="rel-error" class="modal-error' + (m.error ? '' : ' hidden') + '">' + esc(m.error || '') + '</div>' +
      '<div class="rel-form-grid">' +
        '<div><label class="form-label" for="rel-kind">' + esc(t('rel.kind')) + '</label>' +
          '<select class="form-control" id="rel-kind"><option value="person"' + selKind('person') + '>' + esc(kindLabel('person')) + '</option><option value="company"' + selKind('company') + '>' + esc(kindLabel('company')) + '</option></select></div>' +
        '<div><label class="form-label" for="rel-relation">' + esc(t('rel.relation')) + '</label>' +
          '<input class="form-control" type="text" id="rel-relation" maxlength="200" placeholder="' + esc(t('rel.relationPh')) + '" value="' + esc(m.relation || '') + '"></div>' +
        '<div class="full"><label class="form-label" for="rel-name">' + esc(t('rel.name')) + ' <span class="req">*</span></label>' +
          '<input class="form-control" type="text" id="rel-name" maxlength="300" placeholder="' + esc(t('rel.namePh')) + '" value="' + esc(m.name || '') + '"></div>' +
        '<div class="full"><label class="form-label" for="rel-pep">' + esc(t('rel.pep')) + '</label>' +
          '<div class="rel-pep-row"><select class="select" id="rel-pep">' + relPepOptionsHtml(m) + '</select>' +
          '<input type="search" id="rel-pep-search" placeholder="' + esc(t('rel.pepSearchPh')) + '" aria-label="' + esc(t('rel.pepSearchPh')) + '" value="' + esc(m.pepQuery || '') + '" autocomplete="off" spellcheck="false"></div></div>' +
        '<div class="full"><label class="form-label" for="rel-note">' + esc(t('rel.note')) + '</label>' +
          '<textarea class="textarea" id="rel-note" maxlength="2000" placeholder="' + esc(t('rel.notePh')) + '">' + esc(m.note || '') + '</textarea></div>' +
        '<div class="full"><label class="form-label" for="rel-source-url">' + esc(t('rel.sourceUrl')) + '</label>' +
          '<input class="form-control" type="url" id="rel-source-url" maxlength="1000" placeholder="' + esc(t('rel.sourceUrlPh')) + '" value="' + esc(m.source_url || '') + '"></div>' +
      '</div>' +
    '</div>' +
    '<div class="modal-foot">' +
      '<button type="button" class="btn" data-act="modal-close">' + esc(t('common.cancel')) + '</button>' +
      '<button type="submit" class="btn primary" id="rel-submit"' + (m.busy ? ' disabled' : '') + '>' + esc(m.busy ? t('common.saving') : t('rel.save')) + '</button>' +
    '</div></form></div>';
}

function syncRelModalFromDom() {
  const m = state.relModal;
  if (!m) return;
  const g = id => { const el = $('#' + id); return el ? el.value : ''; };
  m.kind = g('rel-kind') === 'company' ? 'company' : 'person';
  m.name = g('rel-name').trim();
  m.relation = g('rel-relation').trim();
  m.note = g('rel-note');
  m.source_url = g('rel-source-url').trim();
  m.person_id = g('rel-pep');
}

async function saveRelatedModal() {
  const m = state.relModal;
  if (!m || m.busy) return;
  syncRelModalFromDom();
  if (!m.name) {
    m.error = t('rel.nameRequired');
    const errEl = $('#rel-error');
    if (errEl) { errEl.textContent = m.error; errEl.classList.remove('hidden'); }
    const nameEl = $('#rel-name'); if (nameEl) nameEl.focus();
    return;
  }
  m.busy = true;
  m.error = null;
  const btn = $('#rel-submit');
  if (btn) { btn.disabled = true; btn.textContent = t('common.saving'); }
  const errEl = $('#rel-error');
  if (errEl) { errEl.textContent = ''; errEl.classList.add('hidden'); }
  const body = {
    kind: m.kind,
    name: m.name,
    relation: m.relation || '',
    note: m.note || '',
    source_url: m.source_url || '',
    person_id: m.person_id ? Number(m.person_id) : null,
  };
  try {
    if (m.mode === 'edit' && m.id) await api('/api/related/' + encodeURIComponent(m.id), { method: 'PUT', body: body });
    else await api('/api/related', { method: 'POST', body: body });
    state.relModal = null;
    if (state.modal && state.modal.type === 'related') state.modal = null;
    renderModal();
    toast(t('rel.saved'), 'ok');
    await loadRelated(true);
    if (state.person.open && state.person.id) loadPerson(state.person.id, true);
  } catch (e) {
    m.busy = false;
    m.error = localizeError(e) + (e && e.detail ? ' ' + e.detail : '');
    if (btn) { btn.disabled = false; btn.textContent = t('rel.save'); }
    if (errEl) { errEl.textContent = m.error; errEl.classList.remove('hidden'); }
  }
}

function findRelatedItem(id) {
  const inList = (state.rel.items || []).find(x => String(x.id) === String(id));
  if (inList) return inList;
  const onPerson = (state.person.data && Array.isArray(state.person.data.related)) ? state.person.data.related : [];
  return onPerson.find(x => String(x.id) === String(id)) || null;
}

async function deleteRelated(id, name) {
  const it = findRelatedItem(id);
  const nm = name || (it && it.name) || '';
  if (!window.confirm(t('rel.deleteConfirm', { name: nm }))) return;
  try {
    await api('/api/related/' + encodeURIComponent(id), { method: 'DELETE' });
    toast(t('rel.deleted'), 'ok');
    await loadRelated(true);
    if (state.person.open && state.person.id) loadPerson(state.person.id, true);
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

// ===========================================================================
// History page: sync runs + change journal
// ===========================================================================
function setHistTab(tab) {
  tab = tab === 'changes' ? 'changes' : 'runs';
  if (state.hist.tab === tab) return;
  state.hist.tab = tab;
  try { history.replaceState(null, '', '#/history?tab=' + tab); } catch (e) { /* ignore */ }
  if (state.route === 'history') {
    renderHistory();
    loadRouteData();
  }
}

function histTabsHtml() {
  const h = state.hist;
  return '<div class="tabs" id="hist-tabs" role="tablist">' +
    '<button type="button" class="tab-btn' + (h.tab === 'runs' ? ' active' : '') + '" data-act="hist-tab" data-tab="runs">' +
      esc(t('hist.tabRuns')) + ' <span class="tab-count" id="hist-count-runs">' + esc(h.runsLoaded ? h.runsTotal : '…') + '</span></button>' +
    '<button type="button" class="tab-btn' + (h.tab === 'changes' ? ' active' : '') + '" data-act="hist-tab" data-tab="changes">' +
      esc(t('hist.tabChanges')) + ' <span class="tab-count" id="hist-count-changes">' + esc(h.changesLoaded ? h.changesTotal : '…') + '</span></button>' +
    '</div>';
}

function updateHistCounts() {
  const h = state.hist;
  const a = $('#hist-count-runs'); if (a) a.textContent = h.runsLoaded ? String(h.runsTotal) : '…';
  const b = $('#hist-count-changes'); if (b) b.textContent = h.changesLoaded ? String(h.changesTotal) : '…';
}

function renderHistory() {
  const v = $('#view');
  if (!v) return;
  const h = state.hist;
  const tab = h.tab === 'changes' ? 'changes' : 'runs';
  const actionOpts = [['', 'hist.allActions']].concat(ACTIONS.map(a => [a, ACT_KEYS[a] || a]));
  v.innerHTML =
    '<div class="page-head"><div>' +
      '<h1 class="page-title">' + esc(t('title.history')) + '</h1>' +
      '<div class="page-sub">' + esc(t('hist.sub')) + '</div>' +
    '</div></div>' +
    '<div class="card">' +
      histTabsHtml() +
      '<div id="runs-wrap"' + (tab === 'runs' ? '' : ' class="hidden"') + '></div>' +
      '<div id="changes-wrap"' + (tab === 'changes' ? '' : ' class="hidden"') + '>' +
        '<div class="filters-row">' +
          '<input type="search" class="input" id="hist-q" placeholder="' + esc(t('hist.searchPh')) + '" aria-label="' + esc(t('hist.searchPh')) + '" value="' + esc(h.q || '') + '" autocomplete="off" spellcheck="false">' +
          '<select class="select" id="hist-action">' + actionOpts.map(o => '<option value="' + esc(o[0]) + '"' + ((h.action || '') === o[0] ? ' selected' : '') + '>' + esc(t(o[1])) + '</option>').join('') + '</select>' +
        '</div>' +
        '<div id="changes-table"></div>' +
      '</div>' +
    '</div>';
  renderRunsWrap();
  renderChangesTable();
}

// ---- runs ------------------------------------------------------------------
function pagerHtml(prefix, total, offset, limit) {
  const pages = Math.max(1, Math.ceil(total / limit));
  const page = Math.min(pages, Math.floor(offset / limit) + 1);
  const from = total ? offset + 1 : 0;
  const to = Math.min(offset + limit, total);
  return '<div class="pager">' +
    '<span>' + esc(t('hist.range', { from: from, to: to, total: total })) + ' · ' + esc(t('hist.pageOf', { page: page, pages: pages })) + '</span>' +
    '<div class="pager-btns">' +
      '<button type="button" class="btn sm" data-act="' + prefix + '-page" data-offset="' + Math.max(0, offset - limit) + '"' + (offset <= 0 ? ' disabled' : '') + '>' + esc(t('hist.prev')) + '</button>' +
      '<button type="button" class="btn sm" data-act="' + prefix + '-page" data-offset="' + (offset + limit) + '"' + (offset + limit >= total ? ' disabled' : '') + '>' + esc(t('hist.next')) + '</button>' +
    '</div></div>';
}

function runCountsHtml(r) {
  return '<span class="cell-counts"><span class="c-new">' + esc(r.new_count || 0) + '</span> / ' +
    '<span class="c-upd">' + esc(r.updated_count || 0) + '</span> / ' +
    '<span class="c-ver">' + esc(r.verified_count || 0) + '</span> / ' +
    '<span class="c-mis">' + esc(r.missing_count || 0) + '</span></span>';
}

function renderRunsWrap() {
  const el = $('#runs-wrap');
  if (!el) return;
  const h = state.hist;
  if (h.runsLoading && !h.runsLoaded) {
    el.innerHTML = '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>';
    return;
  }
  if (h.runsError && !h.runsLoaded) {
    el.innerHTML = '<div class="empty-state compact">' +
      '<h2 class="empty-title">' + esc(t('common.loadError', { msg: localizeError(h.runsError) })) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn primary" data-act="runs-reload">' + esc(t('common.refresh')) + '</button></div></div>';
    return;
  }
  const runs = h.runs || [];
  if (!runs.length) {
    el.innerHTML = '<div class="empty-state compact"><div class="empty-text">' + esc(t('hist.noRuns')) + '</div></div>';
    return;
  }
  const rows = runs.map(r => {
    const dur = (r.finished_at && r.started_at) ? fmtDur(r.finished_at - r.started_at) : '—';
    return '<tr class="clickable-row" data-act="open-run" data-run-id="' + esc(r.id) + '">' +
      '<td class="cell-nowrap"><span class="link run-link">#' + esc(r.id) + '</span> ' + statusBadge(r.status) + '</td>' +
      '<td class="cell-date" title="' + esc(fmtTime(r.started_at)) + '">' + esc(fmtTime(r.started_at)) + '</td>' +
      '<td class="cell-date">' + esc(dur) + '</td>' +
      '<td class="cell-nowrap"><span class="badge trigger">' + esc(triggerLabel(r.trigger)) + '</span></td>' +
      '<td class="cell-nowrap">' + esc(r.sources_ok || 0) + ' / ' + esc(r.sources_total || 0) + ((r.sources_error || 0) > 0 ? ' <span class="badge soft-err">' + esc(r.sources_error) + '</span>' : '') + '</td>' +
      '<td class="cell-date">' + esc(r.rows_total || 0) + '</td>' +
      '<td>' + runCountsHtml(r) + '</td>' +
      '<td class="cell-date">' + esc(r.changes_count || 0) + '</td>' +
      '<td class="cell-note">' + (r.error ? '<span class="muted" title="' + esc(r.error) + '">' + esc(truncate(r.error, 80)) + '</span>' : '—') + '</td>' +
      '</tr>';
  }).join('');
  el.innerHTML = '<div class="table-scroll"><table class="reg-table"><thead><tr>' +
    '<th>' + esc(t('hist.colRun')) + '</th><th>' + esc(t('hist.colStarted')) + '</th><th>' + esc(t('hist.colDuration')) + '</th>' +
    '<th>' + esc(t('hist.colTrigger')) + '</th><th>' + esc(t('hist.colSources')) + '</th><th>' + esc(t('hist.colRows')) + '</th>' +
    '<th>' + esc(t('hist.colCounts')) + '</th><th>' + esc(t('hist.colChanges')) + '</th><th>' + esc(t('hist.colError')) + '</th>' +
    '</tr></thead><tbody>' + rows + '</tbody></table></div>' +
    pagerHtml('runs', h.runsTotal, h.runsOffset, h.runsLimit);
}

async function loadRuns(offset) {
  const h = state.hist;
  if (h.runsLoading) return;
  if (offset !== undefined) h.runsOffset = Math.max(0, offset);
  h.runsLoading = true;
  if (state.route === 'history' && h.tab === 'runs') renderRunsWrap();
  try {
    const r = await api('/api/sync/runs?limit=' + h.runsLimit + '&offset=' + h.runsOffset);
    h.runs = Array.isArray(r.runs) ? r.runs : [];
    h.runsTotal = Number(r.total) || 0;
    h.runsError = null;
    h.runsLoaded = true;
  } catch (e) {
    h.runsError = e;
  }
  h.runsLoading = false;
  if (state.route === 'history') {
    updateHistCounts();
    renderRunsWrap();
  }
}

// ---- change journal --------------------------------------------------------
function changeRowHtml(c) {
  let oldV = '—', newV = '—';
  if (c.action === 'updated') {
    oldV = c.old_value ? '<span class="cell-val-old">' + esc(c.old_value) + '</span>' : '—';
    newV = c.new_value ? '<span class="cell-val-new">' + esc(c.new_value) + '</span>' : '—';
  } else if (c.action === 'position_added') {
    newV = c.new_value ? '<span class="cell-val-new">' + esc(c.new_value) + '</span>' : '—';
  } else if (c.action === 'position_removed') {
    oldV = c.old_value ? '<span class="cell-val-old">' + esc(c.old_value) + '</span>' : '—';
  }
  const fieldTxt = c.field ? fieldLabel(c.field) : '';
  const person = c.person_id
    ? '<button type="button" class="link" data-person-id="' + esc(c.person_id) + '" title="' + esc(t('hist.openPerson')) + '">' + esc(c.pib || c.person_code || ('#' + c.person_id)) + '</button>' +
      '<div class="cell-sub">' + esc(c.person_code || '') + '</div>'
    : '<span class="muted">' + esc(c.pib || '') + '</span>';
  return '<tr>' +
    '<td class="cell-date" title="' + esc(fmtTime(c.at)) + '">' + esc(fmtTime(c.at)) + '</td>' +
    '<td class="cell-pep">' + person + '</td>' +
    '<td class="cell-nowrap"><span class="badge soft-accent">' + esc(actionLabel(c.action)) + '</span>' + (fieldTxt ? '<div class="cell-sub">' + esc(txtOrDash(fieldTxt)) + '</div>' : '') + '</td>' +
    '<td>' + oldV + '</td>' +
    '<td>' + newV + '</td>' +
    '<td class="cell-source" title="' + esc(sourceName(c.source_id)) + '">' + esc(truncate(sourceName(c.source_id), 22)) + '</td>' +
    '<td class="cell-nowrap">' + (c.run_id ? '<button type="button" class="link run-link" data-act="open-run" data-run-id="' + esc(c.run_id) + '">#' + esc(c.run_id) + '</button>' : '—') + '</td>' +
    '</tr>';
}
function txtOrDash(s) { return s || '—'; }

function renderChangesTable() {
  const el = $('#changes-table');
  if (!el) return;
  const h = state.hist;
  if (h.changesLoading && !h.changesLoaded) {
    el.innerHTML = '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>';
    return;
  }
  if (h.changesError && !h.changesLoaded) {
    el.innerHTML = '<div class="empty-state compact">' +
      '<h2 class="empty-title">' + esc(t('common.loadError', { msg: localizeError(h.changesError) })) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn primary" data-act="changes-reload">' + esc(t('common.refresh')) + '</button></div></div>';
    return;
  }
  const items = h.changes || [];
  if (!items.length) {
    const filtered = !!(h.action || String(h.q || '').trim());
    el.innerHTML = '<div class="empty-state compact"><div class="empty-text">' + esc(filtered ? t('hist.noChangesFiltered') : t('hist.noChanges')) + '</div></div>';
    return;
  }
  el.innerHTML = '<div class="table-scroll"><table class="reg-table"><thead><tr>' +
    '<th>' + esc(t('hist.colWhen')) + '</th><th>' + esc(t('hist.colPerson')) + '</th><th>' + esc(t('hist.colAction')) + '</th>' +
    '<th>' + esc(t('hist.colOld')) + '</th><th>' + esc(t('hist.colNew')) + '</th><th>' + esc(t('hist.colSource')) + '</th><th>' + esc(t('hist.colRun')) + '</th>' +
    '</tr></thead><tbody>' + items.map(changeRowHtml).join('') + '</tbody></table></div>' +
    pagerHtml('changes', h.changesTotal, h.changesOffset, h.changesLimit);
}

let changesReqSeq = 0;
async function loadChanges(offset) {
  const h = state.hist;
  if (offset !== undefined) h.changesOffset = Math.max(0, offset);
  const seq = ++changesReqSeq;
  h.changesLoading = true;
  if (state.route === 'history' && h.tab === 'changes') renderChangesTable();
  let qs = 'limit=' + h.changesLimit + '&offset=' + h.changesOffset;
  if (h.action) qs += '&action=' + encodeURIComponent(h.action);
  if (String(h.q || '').trim()) qs += '&q=' + encodeURIComponent(String(h.q).trim());
  try {
    const r = await api('/api/registry/history?' + qs);
    if (seq !== changesReqSeq) return;
    h.changes = Array.isArray(r.changes) ? r.changes : [];
    h.changesTotal = Number(r.total) || 0;
    h.changesError = null;
    h.changesLoaded = true;
  } catch (e) {
    if (seq !== changesReqSeq) return;
    h.changesError = e;
  }
  h.changesLoading = false;
  if (state.route === 'history') {
    updateHistCounts();
    renderChangesTable();
  }
}

// ===========================================================================
// Sync run detail modal
// ===========================================================================
async function openRun(id) {
  if (id === null || id === undefined || id === '') return;
  state.runModal = { id: id, loading: true, run: null, error: null };
  state.modal = { type: 'run' };
  renderModal();
  try {
    const r = await api('/api/sync/runs/' + encodeURIComponent(id));
    if (!state.runModal || String(state.runModal.id) !== String(id)) return;
    state.runModal.loading = false;
    state.runModal.run = r.run || null;
    if (!state.runModal.run) state.runModal.error = { message: t('hist.runNotFound'), code: 'not_found' };
  } catch (e) {
    if (!state.runModal || String(state.runModal.id) !== String(id)) return;
    state.runModal.loading = false;
    state.runModal.error = e;
  }
  if (state.modal && state.modal.type === 'run') renderModal();
}

function renderRunModalHtml() {
  const rm = state.runModal;
  if (!rm) return '';
  const title = t('hist.runTitle', { id: rm.id });
  const out = [];
  out.push('<div class="modal xl" role="dialog" aria-modal="true" aria-label="' + esc(title) + '">');
  out.push('<div class="modal-head"><h3 class="modal-title">' + esc(title) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('common.close')) + '" title="' + esc(t('common.close')) + '">✕</button></div>');
  out.push('<div class="modal-body">');
  if (rm.loading) {
    out.push('<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('common.loading')) + '</div></div>');
  } else if (rm.error || !rm.run) {
    const notFound = rm.error && (rm.error.code === 'not_found' || rm.error.code === 'http_404' || rm.error.status === 404);
    const msg = notFound ? t('hist.runNotFound') : t('hist.runLoadError', { msg: localizeError(rm.error) });
    out.push('<div class="empty-state compact"><h2 class="empty-title">' + esc(msg) + '</h2>' +
      '<div class="empty-actions"><button type="button" class="btn" data-act="run-retry" data-run-id="' + esc(rm.id) + '">' + esc(t('common.refresh')) + '</button></div></div>');
  } else {
    const r = rm.run;
    const dur = (r.finished_at && r.started_at) ? fmtDur(r.finished_at - r.started_at) : '—';
    out.push('<div class="run-stats">' +
      '<div class="run-stat new"><div class="k">' + esc(t('hist.colTotals')) + '</div><div class="v">' + esc(r.new_count || 0) + '</div></div>' +
      '<div class="run-stat updated"><div class="k">' + esc(t('hist.colUpd')) + '</div><div class="v">' + esc(r.updated_count || 0) + '</div></div>' +
      '<div class="run-stat verified"><div class="k">' + esc(t('hist.colVer')) + '</div><div class="v">' + esc(r.verified_count || 0) + '</div></div>' +
      '<div class="run-stat remaining"><div class="k">' + esc(t('hist.colMis')) + '</div><div class="v">' + esc(r.missing_count || 0) + '</div></div>' +
      '</div>');
    out.push('<div class="run-meta">' +
      '<span>' + esc(t('hist.runStatus')) + ': ' + statusBadge(r.status) + '</span>' +
      '<span>' + esc(t('hist.runTrigger')) + ': <b>' + esc(triggerLabel(r.trigger)) + '</b></span>' +
      '<span>' + esc(t('hist.runStarted')) + ': <b>' + esc(fmtTime(r.started_at)) + '</b></span>' +
      '<span>' + esc(t('hist.runFinished')) + ': <b>' + esc(r.finished_at ? fmtTime(r.finished_at) : '—') + '</b></span>' +
      '<span>' + esc(t('hist.runDuration')) + ': <b>' + esc(dur) + '</b></span>' +
      '<span>' + esc(t('hist.colSources')) + ': <b>' + esc(r.sources_ok || 0) + '/' + esc(r.sources_total || 0) + '</b>' +
      ((r.sources_error || 0) > 0 ? ' (' + esc(t('status.error')) + ': ' + esc(r.sources_error) + ')' : '') + '</span>' +
      '<span>' + esc(t('hist.colRows')) + ': <b>' + esc(r.rows_total || 0) + '</b></span>' +
      '<span>' + esc(t('hist.colChanges')) + ': <b>' + esc(r.changes_count || 0) + '</b></span>' +
      '<span>' + esc(t('hist.runPositions', { added: r.positions_added || 0, removed: r.positions_removed || 0 })) + '</span>' +
      '</div>');
    if (r.error) out.push('<div class="run-err' + (r.status === 'error' ? ' err' : '') + '"><b>' + esc(t('hist.runError')) + ':</b> ' + esc(r.error) + '</div>');
    out.push('<h4 class="run-section-title">' + esc(t('hist.runPerSource')) + '</h4>');
    const srcs = r.sources || [];
    if (!srcs.length) out.push('<div class="p-empty">' + esc(t('hist.noSources')) + '</div>');
    else {
      out.push('<div class="meta-table-wrap" style="margin-top:0"><table class="reg-table run-src-table"><thead><tr>' +
        '<th>' + esc(t('reg.colSource')) + '</th><th>' + esc(t('hist.colStatus')) + '</th><th>' + esc(t('hist.colRows')) + '</th>' +
        '<th>' + esc(t('hist.colCounts')) + '</th><th>' + esc(t('hist.colDuration')) + '</th><th>' + esc(t('hist.colError')) + '</th>' +
        '</tr></thead><tbody>' +
        srcs.map(s => {
          const sd = (s.finished_at && s.started_at && s.finished_at > s.started_at) ? fmtDur(s.finished_at - s.started_at) : (s.duration_ms ? fmtDur(s.duration_ms) : '—');
          return '<tr>' +
            '<td><div class="cell-name">' + esc(sourceName(s.source_id, s.source_name || '') || s.source_id) + '</div><div class="cell-sub">' + esc(s.source_id || '') + '</div></td>' +
            '<td class="cell-nowrap">' + statusBadge(s.status) + '</td>' +
            '<td class="cell-date">' + esc(s.rows || 0) + (s.pages ? ' <span class="muted">· ' + esc(t('hist.pages', { n: s.pages })) + '</span>' : '') + '</td>' +
            '<td>' + runCountsHtml(s) + '</td>' +
            '<td class="cell-date">' + esc(sd) + '</td>' +
            '<td class="cell-note">' + (s.error ? esc(s.error) : '—') + '</td>' +
            '</tr>';
        }).join('') + '</tbody></table></div>');
    }
  }
  out.push('</div>');
  out.push('<div class="modal-foot"><button type="button" class="btn primary" data-act="modal-close">' + esc(t('common.close')) + '</button></div>');
  out.push('</div>');
  return out.join('');
}

// ===========================================================================
// "Update from URL" modal
// ===========================================================================
function openUrlModal(prefill) {
  state.urlModal = { input: prefill || '', busy: false, result: null, error: null };
  state.modal = { type: 'url' };
  renderModal();
  setTimeout(() => { const el = $('#url-input'); if (el) { el.focus(); try { el.select(); } catch (e) { /* ignore */ } } }, 30);
}

function urlViaLabel(via) {
  if (!via) return '';
  const key = 'url.via.' + via;
  const s = t(key);
  return s === key ? via : s;
}

function metadataTableHtml(md) {
  const m = md || {};
  const cols = m.columns || [];
  const rows = m.rows || [];
  if (!rows.length) return '<div class="modal-note">' + esc(t('url.metaEmpty')) + '</div>';
  const k1 = cols[0] ? cols[0].key : 'field';
  const k2 = cols[1] ? cols[1].key : 'value';
  const lab = c => (lang === 'en' && c && c.label_en) ? c.label_en : ((c && c.label) || '');
  const l1 = lab(cols[0]) || t('url.metaFields');
  const l2 = lab(cols[1]) || t('url.metaValue');
  const body = rows.map(r => {
    const cells = r.cells || {};
    const v1 = cells[k1] !== undefined ? cells[k1] : (cells.field !== undefined ? cells.field : '');
    const v2 = cells[k2] !== undefined ? cells[k2] : (cells.value !== undefined ? cells.value : '');
    return '<tr><td class="kv-k">' + esc(v1) + '</td><td>' + esc(v2) + '</td></tr>';
  }).join('');
  return '<div class="meta-table-wrap"><table class="kv-table"><thead><tr><th>' + esc(l1) + '</th><th>' + esc(l2) + '</th></tr></thead><tbody>' + body + '</tbody></table></div>';
}

function urlResultHtml() {
  const u = state.urlModal;
  if (!u) return '';
  let h = '';
  if (u.error) {
    const msg = (u.error.code === 'invalid_input' && u.error.message) ? u.error.message : t('url.error', { msg: localizeError(u.error) });
    h += '<div class="modal-error">' + esc(msg) + '</div>';
  }
  const r = u.result;
  if (!r) return h;
  if (r.matched) {
    const m = r.matched;
    const nm = (lang === 'en' && m.name_en) ? m.name_en : m.name;
    h += '<div class="match-card ok">' +
      '<div class="match-head"><span class="badge soft-ok">' + esc(t('url.matched')) + '</span></div>' +
      '<div class="match-meta">' + esc(t('url.matchedMeta', { name: nm, id: m.id, via: urlViaLabel(m.via) })) + '</div>' +
      '<div class="match-meta mono">' + esc(r.url || '') + '</div>' +
      '<div class="match-actions">' +
        '<button type="button" class="btn primary" data-act="url-sync" data-id="' + esc(m.id) + '">' + esc(t('url.syncSource')) + '</button>' +
        '<button type="button" class="btn" data-act="url-edit-source" data-id="' + esc(m.id) + '">' + esc(t('url.editSource')) + '</button>' +
      '</div></div>';
    return h;
  }
  const md = r.metadata || {};
  h += '<div class="match-card generic">' +
    '<div class="match-head"><span class="badge soft-warn">' + esc(t('url.unmatched')) + '</span></div>' +
    '<div class="match-meta">' + esc(t('url.unmatchedSub')) + '</div>' +
    '<div class="match-actions"><button type="button" class="btn primary" data-act="url-create-source">' + esc(t('url.createSource')) + '</button></div>' +
    '</div>';
  if (md.title) h += '<div class="meta-title">' + esc(md.title) + '</div>';
  h += '<div class="meta-url">' + esc(md.url || r.url || '') + '</div>';
  h += metadataTableHtml(md);
  const ws = md.warnings || [];
  if (ws.length) {
    h += '<div class="modal-note">' + esc(t('url.warnCount', { n: ws.length })) + '</div>' +
      '<div class="warnings">' + ws.map(w =>
        '<div class="warning-item' + (w.level === 'info' ? ' info' : '') + '"><span class="w-dot">' + (w.level === 'info' ? 'i' : '!') + '</span><span>' + esc(w.message || w.code || '') + '</span></div>'
      ).join('') + '</div>';
  }
  return h;
}

function paintUrlResult() {
  const u = state.urlModal;
  if (!u) return;
  const btn = $('#url-check-btn');
  if (btn) { btn.disabled = !!u.busy; btn.innerHTML = u.busy ? '<span class="spinner xs"></span>' + esc(t('url.checking')) : esc(t('url.check')); }
  const inp = $('#url-input');
  if (inp) { inp.disabled = !!u.busy; if (document.activeElement !== inp) inp.value = u.input || ''; }
  const res = $('#url-result');
  if (res) res.innerHTML = u.busy ? '<div class="empty-state compact"><span class="spinner"></span><div class="empty-text">' + esc(t('url.checking')) + '</div></div>' : urlResultHtml();
}

function renderUrlModalHtml() {
  const u = state.urlModal;
  if (!u) return '';
  return '<div class="modal wide" role="dialog" aria-modal="true" aria-label="' + esc(t('url.title')) + '">' +
    '<div class="modal-head"><h3 class="modal-title">' + esc(t('url.title')) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('common.close')) + '" title="' + esc(t('common.close')) + '">✕</button></div>' +
    '<div class="modal-body">' +
      '<div class="modal-note" style="margin-top:0;margin-bottom:10px">' + esc(t('url.sub')) + '</div>' +
      '<form id="url-form" novalidate autocomplete="off">' +
        '<label class="ed-label" for="url-input" style="margin-top:0">' + esc(t('url.label')) + '</label>' +
        '<div class="url-input-row">' +
          '<input class="input" type="url" id="url-input" placeholder="' + esc(t('url.placeholder')) + '" value="' + esc(u.input || '') + '" spellcheck="false" autocomplete="off"' + (u.busy ? ' disabled' : '') + '>' +
          '<button type="submit" class="btn primary" id="url-check-btn"' + (u.busy ? ' disabled' : '') + '>' + (u.busy ? '<span class="spinner xs"></span>' + esc(t('url.checking')) : esc(t('url.check'))) + '</button>' +
        '</div>' +
      '</form>' +
      '<div id="url-result">' + (u.busy ? '' : urlResultHtml()) + '</div>' +
    '</div>' +
    '<div class="modal-foot"><button type="button" class="btn" data-act="modal-close">' + esc(t('common.close')) + '</button></div>' +
    '</div>';
}

async function submitUrlCheck() {
  const u = state.urlModal;
  if (!u || u.busy) return;
  const inp = $('#url-input');
  u.input = inp ? inp.value.trim() : String(u.input || '').trim();
  if (!u.input) {
    u.error = { message: t('url.needUrl'), code: 'invalid_input' };
    u.result = null;
    const res = $('#url-result');
    if (res) res.innerHTML = urlResultHtml();
    if (inp) inp.focus();
    return;
  }
  u.busy = true; u.error = null; u.result = null;
  paintUrlResult();
  try {
    const r = await api('/api/registry/url', { method: 'POST', body: { url: u.input } });
    if (state.urlModal !== u) return;
    u.busy = false;
    u.result = r;
  } catch (e) {
    if (state.urlModal !== u) return;
    u.busy = false;
    u.error = e;
  }
  paintUrlResult();
}

// ===========================================================================
// Settings page
// ===========================================================================
function settingsSyncInfoHtml() {
  const s = state.settings || {};
  const on = !!s.auto_sync;
  const last = lastSyncAt();
  const out = [];
  out.push('<div>' + esc(t('dash.lastSync', { time: last ? fmtTime(last) : t('set.syncNever') })) + '</div>');
  if (on) out.push('<div>' + esc(autoSyncLine()) + '</div>');
  else out.push('<div><b>' + esc(t('dash.autoOff')) + '</b> · ' + esc(t('dash.autoOffSub')) + '</div>');
  if (syncRunning() && state.syncJob) {
    const job = state.syncJob;
    out.push('<div><span class="spinner xs" style="display:inline-block;vertical-align:middle;margin-right:6px"></span>' + esc(t('sync.progress', { done: job.sources_done || 0, total: job.sources_total || 0 })) + '</div>');
  }
  return out.join('');
}

function healthGridHtml() {
  const h = state.health || {};
  const b = state.backups || {};
  const persons = (h.persons !== undefined && h.persons !== null) ? h.persons : ((state.registry.stats && state.registry.stats.total) || 0);
  const items = [
    [t('set.dataDir'), h.data_dir || '—'],
    [t('set.portable'), h.portable ? t('set.yes') : t('set.no')],
    [t('set.dbSize'), fmtBytes(h.db_size || b.db_size || 0)],
    [t('set.dbEntries'), String(persons)],
    [t('set.cacheStats', { n: h.cache_pages || 0, size: fmtBytes(h.cache_bytes || 0) }), ''],
  ];
  return '<div class="health-grid">' + items.map(it =>
    '<div class="health-item"><span class="health-k">' + esc(it[0]) + '</span>' + (it[1] ? '<span class="health-v" title="' + esc(it[1]) + '">' + esc(it[1]) + '</span>' : '') + '</div>'
  ).join('') + '</div>';
}

function settingsSourcesHtml() {
  const list = registrySources();
  if (!list.length) return '<div class="set-hint">' + esc(t('set.sourcesNone')) + '</div>';
  const regular = list.filter(s => !isSnapshotSource(s));
  const on = regular.filter(s => s.enabled).length;
  const rows = list.map(s => {
    if (isSnapshotSource(s)) {
      const bits = [s.id, t('snap.records', { n: Number(s.person_count) || 0 })];
      return '<div class="mini-src-row is-snapshot">' +
        '<div class="mini-src-main"><b>' + esc(sourceDisplayName(s) || s.id) + '</b> <span>' + esc(bits.join(' · ')) + '</span></div>' +
        '<div class="mini-src-actions">' +
        '<span class="badge builtin">' + esc(t('snap.badge')) + '</span>' +
        '<button type="button" class="btn sm" data-act="snapshot-open">' + esc(snapshotActionLabel(s)) + '</button>' +
        '</div></div>';
    }
    const reg = s.registry || null;
    const bits = [s.id];
    if (reg && reg.category) bits.push(categoryLabel(reg.category));
    return '<div class="mini-src-row">' +
      '<div class="mini-src-main"><b>' + esc(sourceDisplayName(s) || s.id) + '</b> <span>' + esc(bits.join(' · ')) + '</span></div>' +
      '<div class="mini-src-actions">' +
      '<span class="badge ' + (s.enabled ? 'soft-ok' : 'soft-muted') + '">' + esc(s.enabled ? t('set.enabled') : t('set.disabled')) + '</span>' +
      '<button type="button" class="btn sm" data-act="edit-source" data-id="' + esc(s.id) + '">' + esc(t('sources.edit')) + '</button>' +
      '</div></div>';
  }).join('');
  return '<div class="set-hint" style="margin-bottom:4px">' + esc(t('set.sourcesStats', { on: on, total: regular.length })) + '</div>' + rows;
}

function backupsHtml() {
  const b = state.backups;
  let h = '';
  if (b.dir) h += '<div class="set-hint" style="margin-top:8px">' + esc(t('set.backupDir')) + ': <span class="mono">' + esc(b.dir) + '</span></div>';
  if (!b.loaded) return h + '<div class="set-hint" style="margin-top:6px">' + esc(t('common.loading')) + '</div>';
  if (b.err) return h + '<div class="set-hint" style="margin-top:6px">' + esc(b.err) + '</div>';
  if (!b.items.length) return h + '<div class="set-hint" style="margin-top:6px">' + esc(t('set.backupsNone')) + '</div>';
  return h + b.items.map(it =>
    '<div class="backup-row"><span class="backup-name" title="' + esc(it.name) + '">' + esc(it.name) + '</span>' +
    '<span class="backup-meta">' + esc(fmtBytes(it.bytes)) + ' · ' + esc(fmtTime(it.created_at)) + '</span></div>'
  ).join('');
}

function renderSettingsControls() {
  const s = state.settings || {};
  const setVal = (id, v) => { const el = $('#' + id); if (el) el.value = v; };
  const setChk = (id, v) => { const el = $('#' + id); if (el) el.checked = !!v; };
  setVal('set-lang', lang === 'en' ? 'en' : 'uk');
  setVal('set-theme', s.theme || 'system');
  setVal('set-fmt', s.default_format || 'xlsx');
  setVal('set-sep', s.csv_sep === '\t' ? '\t' : (s.csv_sep || ';'));
  setChk('set-auto-sync', s.auto_sync !== false);
  setVal('set-auto-hours', String(autoIntervalHours()));
}

function renderSettingsData() {
  const si = $('#settings-sync-info'); if (si) si.innerHTML = settingsSyncInfoHtml();
  const sh = $('#settings-health'); if (sh) sh.innerHTML = healthGridHtml();
  const ss = $('#settings-sources'); if (ss) ss.innerHTML = settingsSourcesHtml();
  const sb = $('#settings-backups'); if (sb) sb.innerHTML = backupsHtml();
  const sa = $('#settings-about'); if (sa) sa.innerHTML = aboutHtml();
}

function renderSettings() {
  const v = $('#view');
  if (!v) return;
  const s = state.settings || {};
  const sel = (val, cur) => (val === cur ? ' selected' : '');
  const fmt = s.default_format || 'xlsx';
  const sep = s.csv_sep || ';';
  const theme = s.theme || 'system';
  const on = s.auto_sync !== false;
  v.innerHTML =
    '<div class="page-head"><div>' +
      '<h1 class="page-title">' + esc(t('title.settings')) + '</h1>' +
      '<div class="page-sub">' + esc(t('set.sub')) + '</div>' +
    '</div></div>' +
    '<div class="settings-stack">' +
      // auto-update
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.autoTitle')) + '</h3></div>' +
        '<div class="card-body">' +
          '<div class="sync-note">' + esc(t('set.autoHint')) + '</div>' +
          '<div class="set-grid" style="margin-top:12px">' +
            '<div class="set-row full"><label class="set-toggle"><input type="checkbox" id="set-auto-sync"' + (on ? ' checked' : '') + '>' +
              '<span class="set-toggle-text"><span class="set-toggle-title">' + esc(t('set.autoToggle')) + '</span></span></label></div>' +
            '<div class="set-row"><label class="set-label" for="set-auto-hours">' + esc(t('set.autoInterval')) + '</label>' +
              '<input class="set-input-num" type="number" id="set-auto-hours" min="1" max="168" step="1" value="' + esc(autoIntervalHours()) + '" inputmode="numeric"></div>' +
          '</div>' +
          '<div class="set-actions"><button type="button" class="btn primary" data-act="settings-save-auto">' + esc(t('common.save')) + '</button></div>' +
          '<div class="set-sync-info" id="settings-sync-info"></div>' +
        '</div></div>' +
      // appearance
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.appearanceTitle')) + '</h3></div>' +
        '<div class="card-body"><div class="set-grid">' +
          '<div class="set-row"><label class="set-label" for="set-lang">' + esc(t('set.lang')) + '</label>' +
            '<select class="form-control" id="set-lang"><option value="uk"' + sel('uk', lang) + '>Українська</option><option value="en"' + sel('en', lang) + '>English</option></select></div>' +
          '<div class="set-row"><label class="set-label" for="set-theme">' + esc(t('set.theme')) + '</label>' +
            '<select class="form-control" id="set-theme">' +
              '<option value="system"' + sel('system', theme) + '>' + esc(t('set.themeSystem')) + '</option>' +
              '<option value="light"' + sel('light', theme) + '>' + esc(t('set.themeLight')) + '</option>' +
              '<option value="dark"' + sel('dark', theme) + '>' + esc(t('set.themeDark')) + '</option>' +
            '</select></div>' +
        '</div></div></div>' +
      // export
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.exportTitle')) + '</h3></div>' +
        '<div class="card-body"><div class="set-grid">' +
          '<div class="set-row"><label class="set-label" for="set-fmt">' + esc(t('set.defaultFormat')) + '</label>' +
            '<select class="form-control" id="set-fmt">' +
              ['xlsx', 'csv', 'json', 'txt', 'xml'].map(f => '<option value="' + f + '"' + sel(f, fmt) + '>' + f.toUpperCase() + '</option>').join('') +
            '</select></div>' +
          '<div class="set-row"><label class="set-label" for="set-sep">' + esc(t('set.csvSep')) + '</label>' +
            '<select class="form-control" id="set-sep">' +
              '<option value=";"' + sel(';', sep) + '>' + esc(t('export.sepSemicolon')) + '</option>' +
              '<option value=","' + sel(',', sep) + '>' + esc(t('export.sepComma')) + '</option>' +
              '<option value="\t"' + sel('\t', sep) + '>' + esc(t('export.sepTab')) + '</option>' +
              '<option value="|"' + sel('|', sep) + '>' + esc(t('export.sepPipe')) + '</option>' +
            '</select></div>' +
        '</div>' +
        '<div class="set-actions"><button type="button" class="btn primary" data-act="settings-save-export">' + esc(t('common.save')) + '</button></div>' +
        '<div class="set-hint" style="margin-top:8px">' + esc(t('set.exportHint')) + '</div>' +
        '</div></div>' +
      // sources
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.sourcesTitle')) + '</h3>' +
        '<div class="row-wrap"><button type="button" class="btn sm" data-act="sources-open">' + esc(t('set.manageSources')) + '</button>' +
        '<button type="button" class="btn sm primary" data-act="source-new">' + esc(t('set.addSource')) + '</button></div></div>' +
        '<div class="card-body"><div class="sync-note">' + esc(t('set.sourcesHint')) + '</div>' +
        '<div id="settings-sources" style="margin-top:10px"></div></div></div>' +
      // data & backups
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.dataTitle')) + '</h3></div>' +
        '<div class="card-body">' +
          '<div id="settings-health"><div class="set-hint">' + esc(t('common.loading')) + '</div></div>' +
          '<div class="set-block">' +
            '<h4 class="set-block-title">' + esc(t('set.backupsTitle')) + '</h4>' +
            '<div class="set-hint">' + esc(t('set.backupsHint')) + '</div>' +
            '<div class="set-actions">' +
              '<button type="button" class="btn" data-act="backup-create">' + esc(t('set.createBackup')) + '</button>' +
              '<button type="button" class="btn" data-act="open-exports-folder">' + esc(t('set.openExports')) + '</button>' +
              '<button type="button" class="btn" data-act="clear-cache">' + esc(t('set.clearCache')) + '</button>' +
            '</div>' +
            '<div id="settings-backups" class="backup-list"></div>' +
          '</div>' +
        '</div></div>' +
      // about & diagnostics (version, updates, folders, log)
      '<div class="card" id="settings-about-card"><div class="card-head"><h3 class="card-title">' + esc(t('set.aboutTitle')) + '</h3></div>' +
        '<div class="card-body"><div id="settings-about"></div></div></div>' +
      // help
      '<div class="card"><div class="card-head"><h3 class="card-title">' + esc(t('set.helpTitle')) + '</h3></div>' +
        '<div class="card-body">' +
          '<div class="sync-note">' + esc(t('set.helpHint')) + '</div>' +
          '<div class="set-actions"><button type="button" class="btn" data-act="help-open">' + esc(t('set.openHelp')) + '</button></div>' +
        '</div></div>' +
    '</div>';
  renderSettingsControls();
  renderSettingsData();
}

async function loadSettingsData() {
  renderSettingsData();
  loadHealth();
  loadSources();
  loadBackups();
  loadDiagnostics();
}

async function loadBackups() {
  try {
    const r = await api('/api/registry/backups');
    state.backups = {
      loaded: true, items: Array.isArray(r.backups) ? r.backups : [],
      dir: r.dir || '', db_path: r.db_path || '', db_size: r.db_size || 0, err: '',
    };
  } catch (e) {
    state.backups.loaded = true;
    state.backups.err = localizeError(e);
  }
  if (state.route === 'settings') renderSettingsData();
}

async function createBackup() {
  try {
    const r = await api('/api/registry/backups', { method: 'POST', body: {} });
    state.backups.loaded = true;
    state.backups.items = Array.isArray(r.backups) ? r.backups : state.backups.items;
    state.backups.err = '';
    if (r.backup && r.backup.name) toast(t('set.backupCreated', { name: r.backup.name }), 'ok');
    if (state.route === 'settings') renderSettingsData();
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

async function clearCacheAction() {
  try {
    await api('/api/cache/clear', { method: 'POST', body: {} });
    toast(t('set.cacheCleared'), 'ok');
    await loadHealth();
    if (state.route === 'settings') renderSettingsData();
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

async function saveAutoSettings() {
  const chk = $('#set-auto-sync'), hrs = $('#set-auto-hours');
  const auto = chk ? !!chk.checked : (state.settings.auto_sync !== false);
  const raw = hrs ? String(hrs.value).trim() : String(autoIntervalHours());
  const n = Number(raw);
  if (!/^\d+$/.test(raw) || !isFinite(n) || n < 1 || n > 168) {
    toast(t('set.autoInvalid'), 'err');
    if (hrs) hrs.focus();
    return;
  }
  const ok = await saveSettings({ auto_sync: auto, sync_interval_hours: Math.round(n) });
  if (ok) {
    toast(t('set.autoSaved'), 'ok');
    renderSettingsControls();
    renderSettingsData();
    paintSync();
  }
}

async function saveExportSettings() {
  const f = $('#set-fmt'), sp = $('#set-sep');
  const patch = {
    default_format: f ? f.value : (state.settings.default_format || 'xlsx'),
    csv_sep: sp ? sp.value : (state.settings.csv_sep || ';'),
  };
  const ok = await saveSettings(patch);
  if (ok) {
    toast(t('set.exportSaved'), 'ok');
    renderSettingsControls();
  }
}

// ===========================================================================
// Built-in updates, about & diagnostics, bundled seed
// ===========================================================================
async function loadDiagnostics() {
  try {
    const d = await api('/api/diagnostics');
    state.diag = d;
  } catch (e) { /* keep previous diagnostics */ }
  if (state.route === 'settings') {
    const sa = $('#settings-about');
    if (sa) sa.innerHTML = aboutHtml();
  }
}

function aboutHtml() {
  const d = state.diag || {};
  const h = state.health || {};
  const u = state.update.info || d.update || {};
  const ver = d.version || h.version || '';
  const row = (k, v) => '<div class="about-row"><div class="about-k">' + esc(k) + '</div><div class="about-v">' + v + '</div></div>';
  const out = [];
  out.push('<div class="about-grid">');
  out.push(row(t('set.aboutVersion'), '<b>AvgD ' + esc(ver) + '</b>'));
  out.push(row(t('set.aboutInstallMode'), esc(t('update.mode.' + (u.install_mode || d.install_mode || 'portable')))));
  out.push(row(t('set.aboutDataDir'), '<span class="mono">' + esc(d.data_dir || h.data_dir || '') + '</span>'));
  out.push(row(t('set.aboutDb'), d.db_path
    ? '<span class="mono">' + esc(d.db_path) + '</span> · ' + esc(fmtBytes(d.db_size || 0)) + ' · ' + esc(t('export.rowsLabel', { n: d.persons || h.persons || 0 }))
    : '—'));
  out.push(row(t('set.aboutSchema'), esc(d.schema_version || h.schema_version || '—')));
  let seedTxt = d.seed_available ? t('set.aboutSeedYes') : t('set.aboutSeedNo');
  if (d.seed_applied && d.seed_applied.applied_at) seedTxt += ' · ' + t('set.aboutSeedApplied', { time: fmtDate(d.seed_applied.applied_at) });
  else if (d.seed_snapshot) seedTxt += ' · ' + d.seed_snapshot;
  out.push(row(t('set.aboutSeed'), esc(seedTxt)));
  out.push(row(t('set.aboutLastBackup'), d.last_backup
    ? '<span class="mono">' + esc(d.last_backup.name) + '</span> · ' + esc(fmtBytes(d.last_backup.bytes || 0))
    : esc(t('set.aboutNone'))));
  out.push(row(t('set.aboutLogs'), '<span class="mono">' + esc(d.log_file || '') + '</span>'));
  out.push('</div>');
  let stTxt = '';
  if (state.update.loading) stTxt = t('update.checking');
  else if (u.error) stTxt = t('update.checkError', { msg: u.error });
  else if (u.state === 'available') stTxt = t('update.availableToast', { v: u.latest });
  else if (u.state === 'uptodate') stTxt = t('update.uptodate');
  out.push('<div class="set-block about-updates">' +
    '<h4 class="set-block-title">' + esc(t('set.aboutUpdateStatus')) + '</h4>' +
    '<label class="set-toggle"><input type="checkbox" id="set-check-updates"' + ((state.settings.check_updates !== false) ? ' checked' : '') + '>' +
      '<span class="set-toggle-text"><span class="set-toggle-title">' + esc(t('set.aboutAutoCheck')) + '</span></span></label>' +
    '<div class="about-update-line">' +
      (stTxt ? '<span class="about-update-status' + (u.state === 'available' ? ' ok' : '') + '">' + esc(stTxt) + '</span>' : '') +
      (u.checked_at ? '<span class="muted">' + esc(t('update.lastChecked', { time: fmtTime(u.checked_at) })) + '</span>' : '') +
    '</div>' +
    '<div class="set-actions">' +
      '<button type="button" class="btn" data-act="update-check"' + (state.update.loading ? ' disabled' : '') + '>' + esc(t('set.aboutCheckNow')) + '</button>' +
      (u.state === 'available' ? '<button type="button" class="btn primary" data-act="update-open">' + esc(t('update.update')) + '</button>' : '') +
    '</div>' +
    '<div class="set-hint">' + esc(t('set.aboutPrivacy')) + '</div>' +
    '</div>');
  out.push('<div class="set-actions">' +
    '<button type="button" class="btn" data-act="open-folder" data-kind="data">' + esc(t('set.aboutOpenData')) + '</button>' +
    '<button type="button" class="btn" data-act="open-folder" data-kind="logs">' + esc(t('set.aboutOpenLogs')) + '</button>' +
    '<button type="button" class="btn" data-act="copy-diag">' + esc(t('set.aboutCopyDiag')) + '</button>' +
    '</div>');
  return out.join('');
}

function diagnosticsText() {
  const d = state.diag || {};
  const u = state.update.info || d.update || {};
  const lines = [
    'AvgD ' + (d.version || ''),
    'install_mode: ' + (d.install_mode || ''),
    'os: ' + (d.os || '') + ' ' + (d.arch || ''),
    'data_dir: ' + (d.data_dir || ''),
    'db_path: ' + (d.db_path || ''),
    'db_size: ' + (d.db_size || 0),
    'schema_version: ' + (d.schema_version || ''),
    'persons: ' + (d.persons || 0),
    'seed_available: ' + (d.seed_available ? 'yes' : 'no'),
    'seed_applied: ' + (d.seed_applied ? JSON.stringify(d.seed_applied) : 'no'),
    'last_backup: ' + (d.last_backup ? d.last_backup.name : 'none'),
    'log_file: ' + (d.log_file || ''),
    'update: state=' + (u.state || '') + ' current=' + (u.current || '') + ' latest=' + (u.latest || '') + ' install_mode=' + (u.install_mode || ''),
  ];
  return lines.join('\n');
}

async function copyDiagnostics() {
  await loadDiagnostics();
  await copyText(diagnosticsText(), t('set.aboutDiagCopied'));
}

async function openFolder(kind) {
  try {
    await api('/api/open-folder', { method: 'POST', body: { kind: kind || 'data' } });
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

async function loadSeedRegistry(el) {
  if (el && el.disabled) return;
  const orig = el ? el.innerHTML : '';
  if (el) {
    el.disabled = true;
    el.innerHTML = '<span class="spinner xs"></span>' + esc(t('reg.loadSeedBusy'));
  }
  try {
    const r = await api('/api/registry/seed', { method: 'POST', body: {} });
    toast(t('reg.loadSeedDone', { n: r.persons || 0 }), 'ok');
    state.registry.page = 1;
    await fetchRegistry(true);
    loadHealth();
  } catch (e) {
    toast(localizeError(e), 'err');
    if (el) { el.disabled = false; el.innerHTML = orig; }
  }
}

async function checkForUpdates(manual) {
  if (state.update.loading) return;
  state.update.loading = true;
  if (state.route === 'settings') {
    const sa = $('#settings-about');
    if (sa) sa.innerHTML = aboutHtml();
  }
  if (manual) toast(t('update.checking'), 'ok');
  let ok = false;
  try {
    const r = await api('/api/update/check');
    state.update.info = r.update || null;
    ok = true;
  } catch (e) {
    state.update.info = Object.assign({}, state.update.info || {}, { error: localizeError(e) });
  }
  state.update.loading = false;
  renderUpdateBanner();
  if (state.route === 'settings') {
    const sa = $('#settings-about');
    if (sa) sa.innerHTML = aboutHtml();
  }
  if (manual) {
    const u = state.update.info;
    if (!ok || !u) toast(t('update.checkError', { msg: (u && u.error) || '' }), 'err');
    else if (u.error) toast(t('update.checkError', { msg: u.error }), 'err');
    else if (u.state === 'available') toast(t('update.availableToast', { v: u.latest }), 'ok');
    else toast(t('update.uptodate'), 'ok');
  }
}

function autoCheckUpdate() {
  if (state.update.autoDone) return;
  state.update.autoDone = true;
  if (state.settings.check_updates === false) return;
  checkForUpdates(false);
}

function renderUpdateBanner() {
  const el = $('#update-banner');
  if (!el) return;
  const u = state.update.info;
  const skip = state.settings.skipped_version || '';
  const modalOpen = state.modal && state.modal.type === 'update';
  const show = !!(u && u.state === 'available' && u.latest && skip !== u.latest && !modalOpen);
  if (!show) {
    el.classList.add('hidden');
    el.innerHTML = '';
    return;
  }
  el.classList.remove('hidden');
  el.innerHTML = '<div class="update-banner-text"><span class="update-dot"></span>' +
    esc(t('update.banner', { latest: u.latest, current: u.current || (state.health && state.health.version) || '' })) + '</div>' +
    '<div class="update-banner-actions">' +
      '<button type="button" class="btn sm primary" data-act="update-open">' + esc(t('update.update')) + '</button>' +
      '<button type="button" class="btn sm ghost" data-act="update-skip">' + esc(t('update.later')) + '</button>' +
    '</div>';
}

function openUpdateModal() {
  if (!state.update.info) {
    checkForUpdates(false).then(() => {
      if (state.update.info && state.update.info.state === 'available') {
        state.modal = { type: 'update' };
        renderModal();
        renderUpdateBanner();
      }
    });
    return;
  }
  state.modal = { type: 'update' };
  renderModal();
  renderUpdateBanner();
}

function updateModalHtml() {
  const u = state.update.info;
  if (!u) return '';
  const out = [];
  out.push('<div class="modal" role="dialog" aria-modal="true" aria-label="' + esc(t('update.title')) + '">');
  out.push('<div class="modal-head"><h3 class="modal-title">' + esc(t('update.title')) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('update.close')) + '" title="' + esc(t('update.close')) + '">✕</button></div>');
  out.push('<div class="modal-body">');
  out.push('<div class="about-grid">' +
    '<div class="about-row"><div class="about-k">' + esc(t('update.current')) + '</div><div class="about-v"><b>AvgD ' + esc(u.current || '') + '</b></div></div>' +
    '<div class="about-row"><div class="about-k">' + esc(t('update.latest')) + '</div><div class="about-v"><b>AvgD ' + esc(u.latest || '') + '</b></div></div>' +
    (u.asset_name ? '<div class="about-row"><div class="about-k">' + esc(t('update.asset')) + '</div><div class="about-v">' + esc(u.asset_name) + (u.asset_size ? ' · ' + esc(fmtBytes(u.asset_size)) : '') + '</div></div>' : '') +
    '<div class="about-row"><div class="about-k">' + esc(t('update.installMode')) + '</div><div class="about-v">' + esc(t('update.mode.' + (u.install_mode || 'portable'))) + '</div></div>' +
    '</div>');
  const notes = String(u.notes || '').trim();
  out.push('<div class="pop-section"><div class="pop-label">' + esc(t('update.notes')) + '</div>' +
    '<div class="update-notes">' + (notes ? esc(notes) : esc(t('update.noNotes'))) + '</div></div>');
  if (u.error) out.push('<div class="pop-error">' + esc(t('update.downloadError', { msg: u.error })) + '</div>');
  if (u.state === 'downloading') {
    const pct = Math.round((u.progress || 0) * 100);
    out.push('<div class="pop-section"><div class="update-progress"><div class="update-progress-bar" style="width:' + Math.max(2, Math.min(100, pct)) + '%"></div></div>' +
      '<div class="pop-note">' + esc(t('update.downloading', { pct: pct })) +
      (u.asset_size ? ' · ' + esc(fmtBytes(u.downloaded || 0)) + ' / ' + esc(fmtBytes(u.asset_size)) : '') + '</div></div>');
  } else if (u.state === 'downloaded') {
    out.push('<div class="pop-note">' + esc(t('update.downloaded')) + '</div>');
    out.push('<div class="pop-note">' + esc(t('update.applyNote')) + '</div>');
  } else if (u.state === 'applying') {
    out.push('<div class="exporting-note"><span class="spinner xs"></span>' + esc(t('update.applying')) + '</div>');
  }
  out.push('</div>');
  out.push('<div class="modal-foot">');
  if (u.state === 'available' || u.state === 'downloaded') {
    out.push('<button type="button" class="btn" data-act="modal-close">' + esc(t('update.later')) + '</button>');
    if (u.state === 'available') out.push('<button type="button" class="btn primary" data-act="update-download">' + esc(t('update.download')) + '</button>');
    else out.push('<button type="button" class="btn primary" data-act="update-apply">' + esc(t('update.apply')) + '</button>');
  } else if (u.state === 'downloading' || u.state === 'applying') {
    out.push('<button type="button" class="btn" disabled>' + esc(t('common.loading')) + '</button>');
  } else {
    out.push('<button type="button" class="btn" data-act="modal-close">' + esc(t('update.close')) + '</button>');
  }
  if (u.html_url) out.push('<a class="btn ghost" href="' + esc(u.html_url) + '" target="_blank" rel="noopener noreferrer">' + esc(t('update.releasePage')) + ' ↗</a>');
  out.push('</div></div>');
  return out.join('');
}

function startUpdatePoll() {
  stopUpdatePoll();
  state.update.poll = setInterval(async () => {
    try {
      const r = await api('/api/update/status');
      if (r.update) state.update.info = r.update;
      if (state.modal && state.modal.type === 'update') renderModal();
      if (state.route === 'settings') {
        const sa = $('#settings-about');
        if (sa) sa.innerHTML = aboutHtml();
      }
    } catch (e) { /* app is restarting — ignore */ }
  }, 600);
}

function stopUpdatePoll() {
  if (state.update.poll) {
    clearInterval(state.update.poll);
    state.update.poll = null;
  }
}

async function runUpdateDownload() {
  const u = state.update.info;
  if (!u) return;
  state.update.info = Object.assign({}, u, { state: 'downloading', error: '', progress: 0, downloaded: 0 });
  if (state.modal && state.modal.type === 'update') renderModal();
  startUpdatePoll();
  try {
    const r = await api('/api/update/download', { method: 'POST', body: {} });
    stopUpdatePoll();
    if (r.update) state.update.info = r.update;
  } catch (e) {
    stopUpdatePoll();
    try {
      const s = await api('/api/update/status');
      if (s.update) state.update.info = s.update;
    } catch (e2) { /* ignore */ }
    state.update.info = Object.assign({}, state.update.info || u, { state: 'available', error: localizeError(e) });
  }
  if (state.modal && state.modal.type === 'update') renderModal();
  if (state.route === 'settings') {
    const sa = $('#settings-about');
    if (sa) sa.innerHTML = aboutHtml();
  }
}

async function runUpdateApply() {
  const u = state.update.info;
  if (!u) return;
  state.update.info = Object.assign({}, u, { state: 'applying', error: '' });
  if (state.modal && state.modal.type === 'update') renderModal();
  try {
    await api('/api/update/apply', { method: 'POST', body: {} });
    startUpdatePoll();
  } catch (e) {
    state.update.info = Object.assign({}, state.update.info, { state: 'downloaded', error: '' });
    if (state.modal && state.modal.type === 'update') renderModal();
    toast(t('update.applyError', { msg: localizeError(e) }), 'err');
  }
}

async function skipUpdateVersion() {
  const u = state.update.info;
  if (!u || !u.latest) return;
  await saveSettings({ skipped_version: u.latest });
  renderUpdateBanner();
  if (state.route === 'settings') {
    const sa = $('#settings-about');
    if (sa) sa.innerHTML = aboutHtml();
  }
}

// ===========================================================================
// Modals: shared render / close
// ===========================================================================
function renderModal() {
  const root = $('#modal-root');
  if (!root) return;
  const m = state.modal;
  if (!m) {
    root.classList.add('hidden');
    root.innerHTML = '';
    return;
  }
  let html = '';
  if (m.type === 'help') html = helpModalHtml();
  else if (m.type === 'export') html = exportModalHtml();
  else if (m.type === 'url') html = renderUrlModalHtml();
  else if (m.type === 'related') html = renderRelatedModalHtml();
  else if (m.type === 'run') html = renderRunModalHtml();
  else if (m.type === 'update') html = updateModalHtml();
  if (!html) {
    state.modal = null;
    root.classList.add('hidden');
    root.innerHTML = '';
    return;
  }
  root.innerHTML = html;
  root.classList.remove('hidden');
}

function closeModal() {
  if (!state.modal) return;
  const wasExport = state.modal.type === 'export';
  const wasUpdate = state.modal.type === 'update';
  state.modal = null;
  if (state.urlModal) state.urlModal = null;
  if (state.runModal) state.runModal = null;
  if (state.relModal) state.relModal = null;
  if (wasExport) state.exp.busy = false;
  renderModal();
  if (wasUpdate) renderUpdateBanner();
}

// ===========================================================================
// Help modal
// ===========================================================================
function helpModalHtml() {
  let h = '<div class="modal wide" role="dialog" aria-modal="true" aria-label="' + esc(t('help.title')) + '">' +
    '<div class="modal-head"><h3 class="modal-title">' + esc(t('help.title')) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('help.close')) + '" title="' + esc(t('help.close')) + '">✕</button></div>' +
    '<div class="modal-body">';
  h += '<div class="help-section"><h3>' + esc(t('help.introTitle')) + '</h3>' + t('help.intro') + '</div>';
  h += '<div class="help-section"><h3>' + esc(t('help.statusTitle')) + '</h3>' + t('help.status') + '</div>';
  h += '<div class="help-section"><h3>' + esc(t('help.exportTitle')) + '</h3>' + t('help.export') + '</div>';
  h += '<div class="help-section"><h3>' + esc(t('help.integrityTitle')) + '</h3>' + t('help.integrity') + '</div>';
  h += '<div class="help-section"><h3>' + esc(t('help.tomlTitle')) + '</h3>' + t('help.tomlNotes') + '<pre class="code">' + esc(t('help.tomlSample')) + '</pre></div>';
  h += '</div><div class="modal-foot"><button type="button" class="btn primary" data-act="modal-close">' + esc(t('help.close')) + '</button></div></div>';
  return h;
}

function openHelp() {
  state.modal = { type: 'help' };
  renderModal();
}

// ===========================================================================
// Export modal: files, clipboard, print, recent exports
// ===========================================================================
function openExportModal(scope) {
  const sel = regSelectedCount();
  let sc = state.exp.scope === 'selected' ? 'selected' : 'all';
  if (scope === 'selected' || scope === 'all') sc = scope;
  else if (sel > 0 && scope === undefined) sc = 'selected';
  if (sc === 'selected' && sel === 0) sc = 'all';
  state.exp.scope = sc;
  state.exp.state = 'idle';
  state.exp.error = null;
  state.exp.last = null;
  state.exp.busy = false;
  state.exp.meta = null;
  state.modal = { type: 'export' };
  renderModal();
  loadExportMeta();
  loadExports();
}

async function loadExportMeta() {
  const e = state.exp;
  const scope = e.scope === 'selected' && regSelectedCount() > 0 ? 'selected' : 'all';
  let meta;
  try {
    const m = await api('/api/registry/export-meta', { method: 'POST', body: regExportRequestBody(scope) });
    meta = { rows: m.rows || 0, columns: m.columns || 0 };
  } catch (err) {
    meta = { rows: scope === 'selected' ? regSelectedCount() : (state.registry.total || 0), columns: null };
  }
  if (!state.modal || state.modal.type !== 'export') return;
  if (e.state === 'complete' || e.busy) return;
  if (e.scope !== scope) return;
  e.meta = meta;
  renderModal();
}

async function loadExports() {
  try {
    const d = await api('/api/exports');
    state.exp.list = Array.isArray(d.exports) ? d.exports : [];
    state.exp.dir = d.dir || '';
    state.exp.listLoaded = true;
  } catch (e) {
    if (!Array.isArray(state.exp.list)) state.exp.list = [];
    state.exp.listLoaded = true;
  }
  if (state.modal && state.modal.type === 'export' && state.exp.state !== 'complete' && !state.exp.busy) {
    const el = $('#export-recent');
    if (el) el.outerHTML = exportRecentHtml();
    else renderModal();
  } else if (state.modal && state.modal.type === 'export' && state.exp.state === 'complete') {
    const el = $('#export-recent');
    if (el) el.outerHTML = exportRecentHtml();
  }
}

function exportRecentHtml() {
  const e = state.exp;
  const out = [];
  out.push('<div class="pop-section" id="export-recent"><div class="pop-label">' + esc(t('export.recent')) + '</div>');
  const list = e.list;
  if (!Array.isArray(list)) out.push('<div class="pop-note">…</div>');
  else if (!list.length) out.push('<div class="pop-note">' + esc(t('export.recentEmpty')) + '</div>');
  else {
    out.push('<div class="recent-exports">' + list.slice(0, 6).map(ex =>
      '<div class="re-item"><div class="re-main"><div class="re-name" title="' + esc(ex.name) + '">' + esc(ex.name) + '</div>' +
      '<div class="re-meta">' + esc(String(ex.format || '').toUpperCase()) + ' · ' + esc(fmtBytes(ex.bytes)) + ' · ' + esc(fmtTime(ex.modified)) + '</div></div>' +
      '<div class="re-actions"><a class="btn sm" href="' + esc(ex.url) + '" download="' + esc(ex.name) + '" title="' + esc(t('export.download')) + '">' + esc(t('export.download')) + '</a>' +
      '<button type="button" class="btn sm ghost" data-act="export-reveal" data-name="' + esc(ex.name) + '" title="' + esc(t('export.reveal')) + '">' + esc(t('export.reveal')) + '</button></div></div>'
    ).join('') + '</div>');
  }
  out.push('<div class="btn-row"><button type="button" class="btn sm" data-act="export-open-folder">' + esc(t('export.openFolder')) + '</button></div></div>');
  return out.join('');
}

function exportModalHtml() {
  const e = state.exp;
  const sel = regSelectedCount();
  if (e.scope === 'selected' && sel === 0) e.scope = 'all';
  const scope = e.scope === 'selected' ? 'selected' : 'all';
  const meta = e.meta;
  const rowCount = meta ? meta.rows : (scope === 'selected' ? sel : (state.registry.total || 0));
  const colCount = meta ? meta.columns : null;
  const hasRows = rowCount > 0;
  const rowsNote = !hasRows
    ? t('export.nothing')
    : (colCount === null ? t('common.loading') : t('export.rowsNote', { rows: rowCount, cols: colCount }));
  const defFmt = (state.settings && state.settings.default_format) || 'xlsx';
  const sep = (state.settings && state.settings.csv_sep) || ';';
  const out = [];
  out.push('<div class="modal wide" role="dialog" aria-modal="true" aria-label="' + esc(t('export.title')) + '">');
  out.push('<div class="modal-head"><h3 class="modal-title">' + esc(t('export.title')) + '</h3>' +
    '<button type="button" class="icon-btn" data-act="modal-close" aria-label="' + esc(t('export.close')) + '" title="' + esc(t('export.close')) + '">✕</button></div>');
  out.push('<div class="modal-body">');

  if (e.state === 'complete' && e.last) {
    const ex = e.last;
    out.push('<div class="pop-success">' +
      '<div class="success-head"><span class="success-ok">✓</span>' + esc(t('export.completeTitle')) + '</div>' +
      '<div class="success-file">' + esc(ex.filename || '') + '</div>' +
      '<div class="success-meta">' + esc(t('export.rowsLabel', { n: ex.rows || 0 })) + ' · ' + esc(t('export.colsLabel', { n: ex.columns || 0 })) + ' · ' + esc(fmtBytes(ex.bytes || 0)) + '</div>' +
      '<div class="success-meta">' + esc(ex.path || '') + '</div>' +
      '<div class="success-actions">' +
        '<a class="btn sm primary" href="' + esc(ex.url || '#') + '" download="' + esc(ex.filename || 'export') + '">↓ ' + esc(t('export.download')) + '</a>' +
        '<button type="button" class="btn sm" data-act="export-reveal" data-name="' + esc(ex.filename || '') + '">' + esc(t('export.reveal')) + '</button>' +
        '<button type="button" class="btn sm" data-act="export-again">' + esc(t('export.again')) + '</button>' +
      '</div></div>');
  } else {
    // scope
    out.push('<div class="pop-section"><div class="pop-label">' + esc(t('export.scopeLabel')) + '</div>' +
      '<div class="seg-btns">' +
        '<button type="button" class="seg-btn' + (scope === 'all' ? ' active' : '') + '" data-act="export-scope" data-scope="all">' + esc(t('export.scopeAll')) + '</button>' +
        '<button type="button" class="seg-btn' + (scope === 'selected' ? ' active' : '') + '" data-act="export-scope" data-scope="selected"' + (sel ? '' : ' disabled') + '>' + esc(t('export.scopeSelected', { n: sel })) + '</button>' +
      '</div>' +
      '<div class="' + (hasRows ? 'pop-note' : 'pop-hint') + '">' + esc(rowsNote) + '</div>' +
      '</div>');
    // file formats
    const fmtBtn = (f, hintKey) => {
      const isDef = defFmt === f;
      return '<button type="button" class="fmt-btn" data-act="export-fmt" data-fmt="' + f + '"' + ((!hasRows || e.busy) ? ' disabled' : '') + '>' +
        '<span class="fmt-name">' + f.toUpperCase() + (isDef ? ' <span class="fmt-default">' + esc(t('export.fmtDefault')) + '</span>' : '') + '</span>' +
        '<span class="fmt-hint">' + esc(t(hintKey)) + '</span></button>';
    };
    out.push('<div class="pop-section"><div class="pop-label">' + esc(t('export.fileTitle')) + '</div>' +
      '<div class="fmt-grid">' + fmtBtn('xlsx', 'export.fmtXlsxHint') + fmtBtn('csv', 'export.fmtCsvHint') + fmtBtn('json', 'export.fmtJsonHint') + fmtBtn('txt', 'export.fmtTxtHint') + fmtBtn('xml', 'export.fmtXmlHint') + '</div>' +
      '<div class="btn-row" style="margin-top:8px"><label style="display:inline-flex;align-items:center;gap:6px;color:var(--muted);font-size:12.5px">' + esc(t('export.sep')) +
        '<select class="select" id="export-sep" style="height:28px;font-size:12.5px">' +
          '<option value=";"' + (sep === ';' ? ' selected' : '') + '>' + esc(t('export.sepSemicolon')) + '</option>' +
          '<option value=","' + (sep === ',' ? ' selected' : '') + '>' + esc(t('export.sepComma')) + '</option>' +
          '<option value="\t"' + (sep === '\t' ? ' selected' : '') + '>' + esc(t('export.sepTab')) + '</option>' +
          '<option value="|"' + (sep === '|' ? ' selected' : '') + '>' + esc(t('export.sepPipe')) + '</option>' +
        '</select></label></div>' +
      '</div>');
    if (e.busy) out.push('<div class="exporting-note"><span class="spinner xs"></span>' + esc(t('export.exporting')) + '</div>');
    // clipboard + print
    out.push('<div class="pop-section"><div class="pop-label">' + esc(t('export.clipTitle')) + '</div>' +
      '<div class="clip-grid">' +
        ['plain', 'tsv', 'md', 'html'].map(k => '<button type="button" class="clip-btn" data-act="export-clip" data-kind="' + k + '"' + ((!hasRows || e.busy) ? ' disabled' : '') + '>' + esc(t('export.clip.' + k)) + '</button>').join('') +
      '</div>' +
      '<div class="print-row"><button type="button" class="btn" data-act="export-print"' + ((!hasRows || e.busy) ? ' disabled' : '') + '>' + esc(t('export.print')) + '</button></div>' +
      '<div class="pop-note">' + esc(t('export.printHint')) + '</div>' +
      '</div>');
    if (e.error) {
      out.push('<div class="pop-error">' + esc(t('export.failed')) + ': ' + esc(localizeError(e.error)) +
        (e.error && e.error.detail ? '<div class="error-detail">' + esc(e.error.detail) + '</div>' : '') + '</div>');
    }
  }
  out.push(exportRecentHtml());
  out.push('</div>');
  out.push('<div class="modal-foot"><button type="button" class="btn" data-act="modal-close">' + esc(t('export.close')) + '</button></div>');
  out.push('</div>');
  return out.join('');
}

async function runExport(format) {
  const e = state.exp;
  if (e.busy) return;
  const scope = e.scope === 'selected' && regSelectedCount() > 0 ? 'selected' : 'all';
  const rowCount = scope === 'selected' ? regSelectedCount() : (state.registry.total || 0);
  if (!rowCount) {
    e.error = { message: t('export.nothing'), code: 'nothing' };
    renderModal();
    return;
  }
  e.scope = scope;
  e.busy = true;
  e.error = null;
  e.last = null;
  renderModal();
  try {
    const body = regExportRequestBody(scope);
    body.format = format;
    body.sep = (state.settings && state.settings.csv_sep) || ';';
    body.name = exportBaseName(scope);
    const r = await api('/api/export', { method: 'POST', body: body });
    e.busy = false;
    e.state = 'complete';
    e.last = r;
    e.listLoaded = false;
    if (state.modal && state.modal.type === 'export') renderModal();
    loadExports();
  } catch (err) {
    e.busy = false;
    e.state = 'idle';
    e.error = err;
    if (state.modal && state.modal.type === 'export') renderModal();
  }
}

function buildClip(kind, tbl) {
  const labels = tbl.labels, rows = tbl.rows;
  if (kind === 'tsv') {
    const clean = s => String(s).replace(/\t/g, ' ').replace(/\r?\n/g, ' ');
    return [labels.map(clean).join('\t')].concat(rows.map(r => r.map(clean).join('\t'))).join('\r\n');
  }
  if (kind === 'md') {
    const clean = s => String(s).replace(/\|/g, '\\|').replace(/\r?\n/g, ' ');
    return ['| ' + labels.map(clean).join(' | ') + ' |', '| ' + labels.map(() => '---').join(' | ') + ' |']
      .concat(rows.map(r => '| ' + r.map(clean).join(' | ') + ' |')).join('\n');
  }
  if (kind === 'html') {
    const clean = s => esc(String(s)).replace(/\r?\n/g, '<br>');
    return '<table border="1" cellspacing="0" cellpadding="4"><thead><tr>' +
      labels.map(l => '<th>' + clean(l) + '</th>').join('') + '</tr></thead><tbody>' +
      rows.map(r => '<tr>' + r.map(c => '<td>' + clean(c) + '</td>').join('') + '</tr>').join('') +
      '</tbody></table>';
  }
  const clean = s => String(s).replace(/\r?\n/g, ' ');
  return [labels.map(clean).join(' | ')].concat(rows.map(r => r.map(clean).join(' | '))).join('\n');
}

async function copyClipboard(kind) {
  const e = state.exp;
  const scope = e.scope === 'selected' && regSelectedCount() > 0 ? 'selected' : 'all';
  let tbl;
  try { tbl = await fetchExportTable(scope); } catch (err) {
    e.error = err;
    if (state.modal && state.modal.type === 'export') renderModal();
    return;
  }
  if (!tbl.rows.length) { toast(t('export.copyEmpty'), 'err'); return; }
  const text = buildClip(kind, tbl);
  let ok = false;
  if (kind === 'html' && navigator.clipboard && navigator.clipboard.write && typeof ClipboardItem !== 'undefined') {
    try {
      const plain = buildClip('plain', tbl);
      await navigator.clipboard.write([new ClipboardItem({
        'text/html': new Blob([text], { type: 'text/html' }),
        'text/plain': new Blob([plain], { type: 'text/plain' }),
      })]);
      ok = true;
    } catch (err) { ok = false; }
  }
  if (!ok) ok = await copyText(text);
  if (ok) toast(t('export.copied', { n: tbl.rows.length }), 'ok');
}

async function revealExport(name) {
  try {
    await api('/api/reveal', { method: 'POST', body: name ? { name: name } : {} });
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

function buildRegistryPrintArea(tbl, scope) {
  const area = $('#print-area');
  if (!area) return;
  const meta = [t('export.printMeta', { rows: tbl.rows.length, cols: tbl.labels.length, time: fmtTime(Date.now()) })];
  if (scope === 'selected') meta.push(t('export.scopeSelected', { n: tbl.rows.length }));
  const head = tbl.labels.map(l => '<th>' + esc(l) + '</th>').join('');
  const body = tbl.rows.map(r => '<tr>' + r.map(c => {
    const s = String(c === null || c === undefined ? '' : c);
    return '<td' + (s.trim() === '' ? ' class="p-empty"' : '') + '>' + esc(s) + '</td>';
  }).join('') + '</tr>').join('');
  area.innerHTML = '<h1>' + esc(t('export.printTitle')) + '</h1>' +
    '<div class="p-meta">' + esc(meta.join(' · ')) + '</div>' +
    '<table><thead><tr>' + head + '</tr></thead><tbody>' + body + '</tbody></table>';
}

async function doPrintRegistry() {
  const e = state.exp;
  const scope = e.scope === 'selected' && regSelectedCount() > 0 ? 'selected' : 'all';
  let tbl;
  try { tbl = await fetchExportTable(scope); } catch (err) { toast(localizeError(err), 'err'); return; }
  if (!tbl.rows.length) { toast(t('export.nothing'), 'err'); return; }
  buildRegistryPrintArea(tbl, scope);
  window.print();
}

// ===========================================================================
// Sources slide-over: list + TOML editor (shared by Settings, registry, dashboard)
// ===========================================================================
const NEW_SOURCE_TOML = [
  'id = "my-source"',
  'name = "Моє джерело"',
  'name_en = "My source"',
  'kind = "html"',
  'enabled = true',
  'match = ["https://example.gov.ua/team*"]',
  'url = "https://example.gov.ua/team"',
  '',
  '[registry]',
  'category = "national"',
  'organization = "Приклад"',
  'country = "Україна"',
  '',
  '[row]',
  'selector = "table tr"',
  '',
  '[[fields]]',
  'key = "pib"',
  'label = "ПІБ"',
  'label_en = "Full name"',
  'selector = "td:nth-child(1)"',
  'transform = ["collapse_ws"]',
  '',
  '[[fields]]',
  'key = "ipn"',
  'label = "ІПН"',
  'label_en = "Tax ID (RNOKPP)"',
  'selector = ""',
  '',
  '[[fields]]',
  'key = "dob"',
  'label = "Дата народження"',
  'label_en = "Date of birth"',
  'selector = ""',
  '',
  '[[fields]]',
  'key = "position"',
  'label = "Посада"',
  'label_en = "Position"',
  'selector = "td:nth-child(2)"',
  'transform = ["collapse_ws"]',
  '',
  '[[fields]]',
  'key = "profile"',
  'label = "Профіль"',
  'label_en = "Profile"',
  'selector = "a @href"',
  'transform = ["abs_url"]',
  ''
].join('\n');

function tomlEsc(s) {
  return String(s === null || s === undefined ? '' : s).replace(/\\/g, '\\\\').replace(/"/g, '\\"');
}

function suggestSourceId(url) {
  const h = hostOf(url).toLowerCase().replace(/^www\./, '');
  let base = h.replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 32) || 'my-source';
  let id = base, i = 2;
  while ((state.sources || []).some(s => s.id === id)) { id = base + '-' + i; i++; }
  return id;
}

function newSourceTomlForUrl(url) {
  const base = String(url || '').trim();
  if (!base) return NEW_SOURCE_TOML;
  const id = suggestSourceId(base);
  const host = hostOf(base) || 'example.gov.ua';
  const escUrl = tomlEsc(base);
  const escMatch = tomlEsc(base.replace(/\*+$/, '') + '*');
  let toml = NEW_SOURCE_TOML;
  toml = toml.replace(/^id = ".*"$/m, () => 'id = "' + tomlEsc(id) + '"');
  toml = toml.replace(/^name = ".*"$/m, () => 'name = "' + tomlEsc(host) + '"');
  toml = toml.replace(/^name_en = ".*"$/m, () => 'name_en = "' + tomlEsc(host) + '"');
  toml = toml.replace(/^url = ".*"$/m, () => 'url = "' + escUrl + '"');
  toml = toml.replace(/^match = \[".*"\]$/m, () => 'match = ["' + escMatch + '"]');
  return toml;
}

function openSources() {
  const ui = state.sourcesUi;
  ui.open = true;
  ui.error = null;
  if (!state.snapshotImport.busy) state.snapshotImport.error = null;
  const bd = $('#sources-backdrop'), pn = $('#sources-panel');
  if (bd) bd.classList.remove('hidden');
  if (pn) pn.classList.remove('hidden');
  renderSourcesPanel();
  loadSources();
}

function closeSources(force) {
  const ui = state.sourcesUi;
  if (!force && ui.editing && ui.dirty) {
    if (!window.confirm(t('editor.dirtyConfirm'))) return;
  }
  ui.open = false;
  ui.editing = null;
  ui.dirty = false;
  ui.error = null;
  ui.test = null; ui.testError = null; ui.testing = false; ui.saving = false;
  const bd = $('#sources-backdrop'), pn = $('#sources-panel');
  if (bd) bd.classList.add('hidden');
  if (pn) pn.classList.add('hidden');
}

function renderSourcesPanel() {
  const ui = state.sourcesUi;
  if (!ui.open) return;
  if (ui.editing) renderEditor();
  else renderSourcesList();
}

function renderSourcesList() {
  const ui = state.sourcesUi;
  const title = $('#so-title'); if (title) title.textContent = t('sources.title');
  const actions = $('#so-head-actions');
  if (actions) actions.innerHTML = '<button type="button" class="btn sm primary" id="src-new" data-act="src-new">+ ' + esc(t('sources.new')) + '</button>';
  const body = $('#sources-body');
  if (!body) return;
  const errs = state.sourceErrors || [];
  let h = '<div class="src-toolbar"><input type="search" class="input" id="src-search" placeholder="' + esc(t('sources.searchPlaceholder')) + '" aria-label="' + esc(t('sources.searchPlaceholder')) + '" value="' + esc(ui.query || '') + '" autocomplete="off" spellcheck="false"></div>';
  if (errs.length) h += '<div class="src-error">' + errs.map(e => '<div>' + esc(e) + '</div>').join('') + '</div>';
  h += '<div id="src-list"></div>';
  body.innerHTML = h;
  renderSrcList();
}

function renderSrcList() {
  const listEl = $('#src-list');
  if (!listEl) return;
  const ui = state.sourcesUi;
  const q = String(ui.query || '').trim().toLowerCase();
  const all = state.sources || [];
  const list = !q ? all : all.filter(s => {
    const hay = [s.id, s.name || '', s.name_en || '', s.description || '', s.kind || '', (s.match || []).join(' '), s.url || '', (s.registry && s.registry.organization) || ''].join(' ').toLowerCase();
    return q.split(/\s+/).every(tm => hay.indexOf(tm) >= 0);
  });
  if (!list.length) {
    listEl.innerHTML = '<div class="src-empty">' + esc(all.length ? t('sources.empty') : '…') + '</div>';
    return;
  }
  listEl.innerHTML = list.map(srcItemHtml).join('');
}

// Read-only card of the offline XML snapshot source: no switch, no TOML
// editor, no duplicate/delete actions — only replacing the file.
function snapshotItemHtml(s) {
  const si = state.snapshotImport;
  const busy = si.busy && si.id === s.id;
  let h = '<div class="src-snap" data-id="' + esc(s.id) + '">';
  h += '<div class="src-item snapshot">';
  h += '<div class="src-main"><div class="src-name">' + esc(sourceDisplayName(s)) +
    ' <span class="badge builtin">' + esc(t('snap.badge')) + '</span></div>';
  h += '<div class="src-id">' + esc(snapshotMetaBits(s).join(' · ')) + '</div>';
  if (s.description) h += '<div class="src-desc">' + esc(s.description) + '</div>';
  h += '</div>';
  h += '<div class="src-actions">';
  h += '<input type="file" id="snap-file" class="hidden" accept=".xml,text/xml,application/xml" data-snap-file="' + esc(s.id) + '" aria-label="' + esc(t('snap.importBtn')) + '">';
  h += '<button type="button" class="btn sm primary" data-act="snapshot-pick"' + (busy ? ' disabled' : '') + '>' +
    (busy ? '<span class="spinner xs"></span>' + esc(t('snap.importing')) : esc(snapshotActionLabel(s))) + '</button>';
  h += '</div></div>';
  if (busy) h += '<div class="snap-progress"><span class="spinner xs"></span><span>' + esc(t('snap.busyHint')) + '</span></div>';
  else if (si.error && si.id === s.id) h += '<div class="src-error snap-err">' + esc(t('snap.importFailed', { msg: si.error })) + '</div>';
  h += '<div class="snap-hint">' + esc(t('snap.hint')) + '</div>';
  h += '</div>';
  return h;
}

async function importSnapshotFile(file, sid) {
  const si = state.snapshotImport;
  if (!file || si.busy) return;
  sid = sid || SNAPSHOT_SOURCE_ID;
  const isXml = /\.xml$/i.test(file.name || '') || /xml/i.test(file.type || '');
  if (!isXml) { toast(t('snap.notXml'), 'err'); return; }
  if (!window.confirm(t('snap.replaceConfirm', { name: file.name || 'XML' }))) return;
  si.busy = true; si.id = sid; si.name = file.name || ''; si.error = null;
  paintSourcesViews();
  let ok = false;
  let msg = '';
  try {
    const resp = await fetch('/api/sources/' + encodeURIComponent(sid) + '/import', {
      method: 'POST',
      headers: { 'Content-Type': file.type || 'application/xml' },
      body: file,
    });
    const text = await resp.text();
    let data = null;
    if (text) { try { data = JSON.parse(text); } catch (e) { data = null; } }
    if (resp.ok && data && data.ok && data.summary) {
      const sum = data.summary;
      ok = true;
      toast(t('snap.imported', {
        rows: sum.rows || 0, 'new': sum.new_count || 0, updated: sum.updated_count || 0,
        verified: sum.verified_count || 0, missing: sum.missing_count || 0,
        sec: ((Number(sum.duration_ms) || 0) / 1000).toFixed(1),
      }), 'ok');
    } else {
      const be = (data && data.error) || {};
      msg = be.message || (text && text.length < 300 ? text : ('HTTP ' + resp.status));
    }
  } catch (e) {
    msg = t('err.offline');
  }
  si.busy = false; si.name = '';
  si.error = ok ? null : (msg || t('err.unknown'));
  if (ok) {
    await afterSourcesChanged();
    paintSourcesViews();
  } else {
    toast(t('snap.importFailed', { msg: si.error }), 'err');
    paintSourcesViews();
  }
}

function srcItemHtml(s) {
  if (isSnapshotSource(s)) return snapshotItemHtml(s);
  const isBuiltin = !!s.builtin;
  const isOverride = !isBuiltin && BUILTIN_IDS.has(s.id);
  const badgeKey = isBuiltin ? 'sources.builtin' : (isOverride ? 'sources.override' : 'sources.custom');
  const badgeCls = isBuiltin || isOverride ? 'builtin' : 'custom';
  const reg = s.registry || null;
  let h = '<div class="src-item' + (s.enabled ? '' : ' disabled') + '" data-id="' + esc(s.id) + '">';
  h += '<label class="switch" title="' + esc(t('sources.enabled')) + '"><input type="checkbox" data-src-act="toggle" data-id="' + esc(s.id) + '" aria-label="' + esc(t('sources.enabled')) + '"' + (s.enabled ? ' checked' : '') + '><span></span></label>';
  h += '<div class="src-main"><div class="src-name">' + esc(sourceDisplayName(s)) +
    ' <span class="badge ' + badgeCls + '">' + esc(t(badgeKey)) + '</span>' +
    ' <span class="badge kind">' + esc(s.kind || '') + '</span>' +
    (reg && reg.category ? ' ' + categoryBadge(reg.category) : '') + '</div>';
  h += '<div class="src-id">' + esc(s.id) + ' · ' + esc(t('sources.fields', { n: s.field_count || 0 })) + (s.url ? ' · ' + esc(truncate(s.url, 72)) : '') + '</div>';
  if (s.description) h += '<div class="src-desc">' + esc(s.description) + '</div>';
  h += '</div>';
  h += '<div class="src-actions">';
  h += '<button type="button" class="btn sm" data-act="src-edit" data-id="' + esc(s.id) + '">' + esc(t('sources.edit')) + '</button>';
  h += '<button type="button" class="btn sm" data-act="src-dup" data-id="' + esc(s.id) + '">' + esc(t('sources.duplicate')) + '</button>';
  if (isBuiltin) {
    h += '<button type="button" class="btn sm" disabled title="' + esc(t('sources.deleteBuiltinHint')) + '">' + esc(t('sources.delete')) + '</button>';
  } else if (isOverride) {
    h += '<button type="button" class="btn sm danger" data-act="src-reset" data-id="' + esc(s.id) + '">' + esc(t('sources.reset')) + '</button>';
  } else {
    h += '<button type="button" class="btn sm danger" data-act="src-delete" data-id="' + esc(s.id) + '">' + esc(t('sources.delete')) + '</button>';
  }
  h += '</div></div>';
  return h;
}

function openSourceEditor(id, opts) {
  opts = opts || {};
  const ui = state.sourcesUi;
  if (id && isSnapshotId(id)) {
    // The offline snapshot is read-only: it has no TOML editor, only the
    // "import / replace XML" action on the source list.
    ui.editing = null;
    if (ui.open) renderSourcesList();
    return;
  }
  ui.error = null; ui.test = null; ui.testError = null; ui.testing = false; ui.saving = false;
  if (id === null || id === undefined || id === '') {
    const toml = opts.prefillUrl ? newSourceTomlForUrl(opts.prefillUrl) : NEW_SOURCE_TOML;
    ui.editing = { mode: 'new', id: '', originalId: '', toml: toml, originalToml: toml, source: null, overridden: false, builtin: false, testUrl: '', refresh: false, loading: false };
    ui.dirty = false;
    renderSourcesPanel();
    const ta = $('#src-toml');
    if (ta) { ta.focus(); try { ta.setSelectionRange(0, 0); ta.scrollTop = 0; } catch (e) { /* ignore */ } }
    return;
  }
  ui.editing = { mode: 'edit', id: id, originalId: id, toml: '', originalToml: '', source: null, overridden: false, builtin: BUILTIN_IDS.has(id), testUrl: '', refresh: false, loading: true };
  ui.dirty = false;
  renderSourcesPanel();
  (async () => {
    try {
      const d = await api('/api/sources/' + encodeURIComponent(id));
      if (!ui.editing || ui.editing.originalId !== id || ui.editing.mode !== 'edit') return;
      ui.editing.source = d.source || null;
      ui.editing.toml = d.toml || '';
      ui.editing.originalToml = d.toml || '';
      ui.editing.overridden = !!d.overridden;
      ui.editing.builtin = !!(d.source && d.source.builtin) || BUILTIN_IDS.has(id);
      ui.editing.loading = false;
      renderEditor();
    } catch (e) {
      if (!ui.editing || ui.editing.originalId !== id) return;
      ui.editing = null;
      ui.dirty = false;
      toast(localizeError(e), 'err');
      if (ui.open) renderSourcesList();
    }
  })();
}

function editorDefaultLabel(c) {
  if (lang === 'en' && c.label_en) return c.label_en;
  return c.label || c.key;
}

function rawCellVal(row, key) {
  const cells = (row && row.cells) || {};
  const v = cells[key];
  return (v === null || v === undefined) ? '' : String(v);
}

function testResultHtml() {
  const ui = state.sourcesUi;
  if (ui.testing) {
    return '<div class="ed-testing"><span class="spinner"></span>' + esc(t('editor.testing')) + '</div>';
  }
  if (ui.testError) {
    const e = ui.testError;
    return '<div class="test-result"><div class="test-head"><span class="test-title">' + esc(t('editor.testTitle')) + '</span></div>' +
      '<div class="ed-error" style="margin-top:8px">' + esc(localizeError(e)) + (e && e.detail ? '\n' + esc(e.detail) : '') + '</div></div>';
  }
  const r = ui.test;
  if (!r) return '';
  let h = '<div class="test-result"><div class="test-head"><span class="test-title">' + esc(t('editor.testTitle')) + '</span>' +
    '<span class="badge ' + (r.from_cache ? 'custom' : 'builtin') + '">' + esc(r.from_cache ? t('editor.testFromCache') : t('editor.testLive')) + '</span>' +
    '<span class="chip">' + esc(t('editor.testedAt', { time: fmtTime(r.fetched_at) })) + '</span>' +
    '</div>';
  h += '<div class="test-summary">' + esc(t('editor.testRows', { rows: r.rows_total || 0, pages: r.pages || 0, ms: r.duration_ms || 0 })) + '</div>';
  h += '<div class="test-summary mono">' + esc(t('editor.testedFrom', { url: r.url || '' })) + '</div>';
  const ws = r.warnings || [];
  if (ws.length) {
    h += '<div class="warnings" style="margin:8px 0 0">' + ws.map(w =>
      '<div class="warning-item' + (w.level === 'info' ? ' info' : '') + '"><span class="w-dot">' + (w.level === 'info' ? 'i' : '!') + '</span><span>' + esc(w.message || w.code || '') + '</span></div>'
    ).join('') + '</div>';
  }
  h += '<div class="pop-label" style="margin-top:12px">' + esc(t('editor.fieldCounts')) + '</div><div class="field-counts">';
  for (const fc of (r.field_counts || [])) {
    const total = fc.total || 0, filled = fc.filled || 0;
    const pct = total ? Math.round((filled / total) * 100) : 0;
    const cls = filled === 0 ? 'zero' : (filled >= total ? 'full' : 'partial');
    const fcLabel = FIELD_KEYS[fc.key] ? fieldLabel(fc.key) : (fc.label || fc.key);
    h += '<div class="fc ' + cls + '"><div class="fc-top"><span class="fc-label" title="' + esc(fc.key) + '">' + esc(fcLabel) + '</span><span class="fc-num">' + filled + '/' + total + '</span></div>' +
      '<div class="fc-bar"><div class="fc-fill" style="width:' + pct + '%"></div></div></div>';
  }
  h += '</div>';
  const rows = r.rows_preview || [];
  const cols = r.columns || [];
  if (rows.length && cols.length) {
    h += '<div class="pop-label" style="margin-top:12px">' + esc(t('editor.preview', { n: rows.length })) + '</div>';
    h += '<div class="test-table-wrap"><table class="test-table"><thead><tr>' +
      cols.map(c => '<th title="' + esc(c.key) + '">' + esc(editorDefaultLabel(c)) + '</th>').join('') + '</tr></thead><tbody>';
    for (const row of rows) {
      h += '<tr>' + cols.map(c => {
        const raw = rawCellVal(row, c.key);
        return '<td' + (raw.trim() === '' ? ' class="empty"' : '') + ' title="' + esc(raw) + '">' + esc(raw) + '</td>';
      }).join('') + '</tr>';
    }
    h += '</tbody></table></div>';
  } else {
    h += '<div class="pop-note">' + esc(t('editor.noRows')) + '</div>';
  }
  h += '</div>';
  return h;
}

function renderEditor() {
  const ui = state.sourcesUi;
  const ed = ui.editing;
  if (!ed) return;
  const isNew = ed.mode === 'new';
  const titleEl = $('#so-title');
  if (titleEl) titleEl.textContent = isNew ? t('editor.newTitle') : t('editor.editTitle', { id: ed.originalId || ed.id });
  const actions = $('#so-head-actions');
  if (actions) actions.innerHTML = '';
  const body = $('#sources-body');
  if (!body) return;
  if (ed.loading) {
    body.innerHTML = '<div class="src-empty"><span class="spinner xs" style="display:inline-block;vertical-align:middle;margin-right:8px"></span>' + esc(t('common.loading')) + '</div>';
    return;
  }
  const isBuiltin = !!(ed.source && ed.source.builtin) || (!!ed.builtin && !ed.overridden);
  const badgeKey = isNew ? '' : (isBuiltin ? 'sources.builtin' : (ed.overridden ? 'sources.override' : 'sources.custom'));
  let h = '<div class="ed-top"><button type="button" class="link" id="ed-back" data-act="src-back">' + esc(t('editor.back')) + '</button>' +
    '<div class="ed-title-row"><h3 class="ed-title">' + esc(isNew ? t('editor.newTitle') : (ed.source ? sourceDisplayName(ed.source) : ed.originalId)) + '</h3>' +
    (badgeKey ? '<span class="badge ' + (ed.overridden || isBuiltin ? 'builtin' : 'custom') + '">' + esc(t(badgeKey)) + '</span>' : '') +
    '</div>';
  if (!isNew && ed.source) {
    h += '<div class="ed-meta"><span class="mono">' + esc(ed.originalId) + '</span><span>' + esc(ed.source.kind || '') + '</span>' +
      (ed.source.url ? '<span class="mono">' + esc(truncate(ed.source.url, 90)) + '</span>' : '') +
      (ed.source.enabled ? '' : '<span class="badge kind">' + esc(t('sources.disabled')) + '</span>') +
      '</div>';
  }
  h += '</div>';
  if (isNew) h += '<div class="ed-note">' + esc(t('editor.newTemplateHint')) + '</div>';
  else if (isBuiltin && !ed.overridden) h += '<div class="ed-note">' + esc(t('editor.overridesNote')) + '</div>';

  h += '<label class="ed-label" for="src-toml">' + esc(t('editor.tomlLabel')) + '</label>';
  h += '<textarea id="src-toml" class="ed-textarea" spellcheck="false" autocomplete="off" autocapitalize="off" wrap="off">' + esc(ed.toml) + '</textarea>';
  h += '<div class="ed-options">' +
    '<input type="text" class="input" id="src-test-url" placeholder="' + esc(t('editor.testUrl')) + '" aria-label="' + esc(t('editor.testUrl')) + '" value="' + esc(ed.testUrl || '') + '" spellcheck="false" autocomplete="off" autocapitalize="off">' +
    '<label class="check"><input type="checkbox" id="src-test-refresh"' + (ed.refresh ? ' checked' : '') + '><span>' + esc(t('editor.refresh')) + '</span></label>' +
    '</div>';
  h += '<div class="ed-actions">' +
    '<button type="button" class="btn primary" id="src-save" data-act="src-save">' + esc(t('editor.save')) + '</button>' +
    '<button type="button" class="btn" id="src-test" data-act="src-test">' + esc(t('editor.test')) + '</button>' +
    '<button type="button" class="btn" id="src-format" data-act="src-format">' + esc(t('editor.format')) + '</button>' +
    '<button type="button" class="btn" id="src-cancel" data-act="src-back">' + esc(t('editor.cancel')) + '</button>' +
    (ed.overridden ? '<span class="spacer"></span><button type="button" class="btn danger" id="src-reset" data-act="src-editor-reset">' + esc(t('editor.builtinReset')) + '</button>' : '') +
    '</div>';
  h += '<div id="src-editor-error" class="ed-error' + (ui.error ? '' : ' hidden') + '">' + esc(ui.error || '') + '</div>';
  h += '<div id="src-test-result">' + testResultHtml() + '</div>';
  h += '<div class="pop-note" style="margin-top:12px">' + esc(t('editor.docsHint')) + '</div>';
  h += '<div class="pop-note" style="margin-top:8px">' + esc(t('editor.registryHint')) + '</div>';
  body.innerHTML = h;
}

function setEditorError(msg) {
  state.sourcesUi.error = msg || null;
  const el = $('#src-editor-error');
  if (!el) return;
  if (msg) { el.textContent = msg; el.classList.remove('hidden'); }
  else { el.textContent = ''; el.classList.add('hidden'); }
}

function setEditorBusy(which, busy) {
  if (which === 'save') {
    const b = $('#src-save');
    if (b) { b.disabled = !!busy; b.textContent = busy ? t('editor.saving') : t('editor.save'); }
  } else if (which === 'test') {
    const b = $('#src-test');
    if (b) { b.disabled = !!busy; b.textContent = busy ? t('editor.testing') : t('editor.test'); }
  }
}

function syncEditorFromDom() {
  const ed = state.sourcesUi.editing;
  if (!ed) return;
  const ta = $('#src-toml'); if (ta) ed.toml = ta.value;
  const tu = $('#src-test-url'); if (tu) ed.testUrl = tu.value;
  const rf = $('#src-test-refresh'); if (rf) ed.refresh = rf.checked;
}

async function testEditor() {
  const ui = state.sourcesUi, ed = ui.editing;
  if (!ed || ui.testing) return;
  syncEditorFromDom();
  ui.testing = true; ui.testError = null; ui.test = null;
  const tr = $('#src-test-result'); if (tr) tr.innerHTML = testResultHtml();
  setEditorBusy('test', true);
  try {
    const body = { toml: ed.toml, refresh: !!ed.refresh };
    if ((ed.testUrl || '').trim()) body.url = ed.testUrl.trim();
    const r = await api('/api/sources/test', { method: 'POST', body: body });
    if (ui.editing !== ed) return;
    ui.testing = false;
    ui.test = r;
  } catch (e) {
    if (ui.editing !== ed) return;
    ui.testing = false;
    ui.testError = e;
  }
  const tr2 = $('#src-test-result'); if (tr2) tr2.innerHTML = testResultHtml();
  setEditorBusy('test', false);
}

async function saveEditor() {
  const ui = state.sourcesUi, ed = ui.editing;
  if (!ed || ui.saving) return;
  syncEditorFromDom();
  setEditorError(null);
  try {
    const parsed = await api('/api/sources/parse', { method: 'POST', body: { toml: ed.toml } });
    const id = parsed.source && parsed.source.id;
    if (!id) throw new Error(t('err.badJson'));
    if (ed.mode === 'new' && (state.sources || []).some(s => s.id === id)) {
      if (!window.confirm(t('editor.newExists', { id: id }))) return;
    }
    ui.saving = true;
    setEditorBusy('save', true);
    await api('/api/sources/' + encodeURIComponent(id), { method: 'PUT', body: { toml: ed.toml } });
    ui.saving = false;
    ui.dirty = false;
    ui.editing = null;
    ui.error = null; ui.test = null; ui.testError = null;
    await afterSourcesChanged();
    toast(t('sources.saved'), 'ok');
    if (ui.open) renderSourcesList();
  } catch (e) {
    ui.saving = false;
    setEditorBusy('save', false);
    setEditorError(localizeError(e) + (e && e.detail ? '\n' + e.detail : ''));
  }
}

async function formatEditor() {
  const ui = state.sourcesUi, ed = ui.editing;
  if (!ed) return;
  syncEditorFromDom();
  setEditorError(null);
  try {
    const parsed = await api('/api/sources/parse', { method: 'POST', body: { toml: ed.toml } });
    if (ui.editing !== ed) return;
    ed.toml = parsed.normalized || ed.toml;
    const ta = $('#src-toml');
    if (ta) ta.value = ed.toml;
    ui.dirty = ed.toml !== ed.originalToml;
  } catch (e) {
    setEditorError(localizeError(e) + (e && e.detail ? '\n' + e.detail : ''));
  }
}

function backToSourcesList() {
  const ui = state.sourcesUi;
  if (ui.dirty && !window.confirm(t('editor.dirtyConfirm'))) return;
  ui.editing = null; ui.dirty = false; ui.error = null; ui.test = null; ui.testError = null; ui.testing = false; ui.saving = false;
  renderSourcesList();
}

async function deleteSource(id, isReset) {
  const ui = state.sourcesUi;
  const s = (state.sources || []).find(x => x.id === id);
  const nm = s ? sourceDisplayName(s) : id;
  const msg = isReset ? t('sources.resetConfirm', { name: nm }) : t('sources.deleteConfirm', { name: nm });
  if (!window.confirm(msg)) return;
  try {
    await api('/api/sources/' + encodeURIComponent(id), { method: 'DELETE' });
    await afterSourcesChanged();
    if (ui.open && !ui.editing) renderSourcesList();
    toast(isReset ? t('sources.resetDone') : t('sources.deleted'), 'ok');
  } catch (e) {
    toast(localizeError(e), 'err');
  }
}

async function resetEditorToBuiltin() {
  const ui = state.sourcesUi, ed = ui.editing;
  if (!ed) return;
  const nm = (ed.source && sourceDisplayName(ed.source)) || ed.originalId;
  if (!window.confirm(t('sources.resetConfirm', { name: nm }))) return;
  try {
    await api('/api/sources/' + encodeURIComponent(ed.originalId), { method: 'DELETE' });
    ui.editing = null; ui.dirty = false; ui.error = null; ui.test = null; ui.testError = null;
    await afterSourcesChanged();
    if (ui.open) renderSourcesList();
    toast(t('sources.resetDone'), 'ok');
  } catch (e) {
    setEditorError(localizeError(e));
  }
}

async function duplicateSource(id) {
  const ui = state.sourcesUi;
  if (ui.busy) return;
  ui.busy = true;
  try {
    const r = await api('/api/sources/' + encodeURIComponent(id) + '/duplicate', { method: 'POST', body: {} });
    ui.busy = false;
    await afterSourcesChanged();
    const newId = r.source && r.source.id;
    toast(t('sources.duplicated', { id: newId || '' }), 'ok');
    if (ui.open && newId) openSourceEditor(newId);
  } catch (e) {
    ui.busy = false;
    toast(localizeError(e), 'err');
    await afterSourcesChanged();
  }
}

async function toggleSource(id, el) {
  if (el) el.disabled = true;
  try {
    await api('/api/sources/' + encodeURIComponent(id) + '/toggle', { method: 'POST', body: {} });
    await afterSourcesChanged();
    toast(t('sources.toggled'), 'ok');
  } catch (e) {
    toast(localizeError(e), 'err');
    await afterSourcesChanged();
  }
}

// ===========================================================================
// Global actions, events, heartbeat, init
// ===========================================================================
const debouncedLoadChanges = debounce(() => {
  if (state.route === 'history') loadChanges(0);
}, 280);
const debouncedRegFetch = debounce(() => {
  if (state.route === 'registry') fetchRegistry(true);
}, 250);

function handleAction(act, el) {
  switch (act) {
    case 'nav': navigate(el.getAttribute('data-route')); return true;
    case 'sync-now': startSync(null, 'manual'); return true;
    case 'sync-source': startSync([el.getAttribute('data-id')], 'manual'); return true;
    case 'sync-dismiss':
      if (state.syncJob) { state.syncDismissed = state.syncJob.id; if (state.syncJob.status !== 'running') state.syncJob = null; }
      paintSync(); return true;
    case 'sources-open': openSources(); return true;
    case 'snapshot-open': openSources(); return true;
    case 'snapshot-pick': { const inp = $('#snap-file'); if (inp) inp.click(); return true; }
    case 'source-new': openSources(); openSourceEditor(null); return true;
    case 'edit-source': { const id = el.getAttribute('data-id'); openSources(); openSourceEditor(id); return true; }
    case 'url-open': openUrlModal(); return true;
    case 'url-sync': { const id = el.getAttribute('data-id'); closeModal(); startSync([id], 'url'); return true; }
    case 'url-edit-source': { const id = el.getAttribute('data-id'); closeModal(); openSources(); openSourceEditor(id); return true; }
    case 'url-create-source': {
      const u = state.urlModal;
      const target = (u && u.result && ((u.result.metadata && u.result.metadata.url) || u.result.url)) || (u && u.input) || '';
      closeModal(); openSources(); openSourceEditor(null, { prefillUrl: target }); return true;
    }
    case 'export-open': openExportModal(); return true;
    case 'reg-export-selected': openExportModal('selected'); return true;
    case 'reg-copy-selected': copyRegistrySelected(); return true;
    case 'reg-clear-sel': regClearSelection(); return true;
    case 'reg-reset': regResetFilters(); return true;
    case 'reg-sort': regToggleSort(el.getAttribute('data-key')); return true;
    case 'reg-page': regGoPage(el.getAttribute('data-page')); return true;
    case 'reg-reload': state.registry.loaded = false; fetchRegistry(); return true;
    case 'hist-tab': setHistTab(el.getAttribute('data-tab')); return true;
    case 'runs-page': loadRuns(Number(el.getAttribute('data-offset')) || 0); return true;
    case 'runs-reload': loadRuns(state.hist.runsOffset); return true;
    case 'changes-page': loadChanges(Number(el.getAttribute('data-offset')) || 0); return true;
    case 'changes-reload': loadChanges(state.hist.changesOffset); return true;
    case 'open-run': { const rid = el.getAttribute('data-run-id'); openRun(Number(rid) || rid); return true; }
    case 'run-retry': openRun(el.getAttribute('data-run-id')); return true;
    case 'modal-close': closeModal(); return true;
    case 'rel-add': {
      const pid = el.hasAttribute('data-person-id') ? el.getAttribute('data-person-id') : null;
      openRelatedModal(pid ? { personId: pid } : {}); return true;
    }
    case 'rel-edit': {
      const it = findRelatedItem(el.getAttribute('data-id'));
      if (it) openRelatedModal({ item: it });
      return true;
    }
    case 'rel-delete': deleteRelated(el.getAttribute('data-id'), el.getAttribute('data-name') || ''); return true;
    case 'rel-reload': loadRelated(); return true;
    case 'person-retry': if (state.person.id) loadPerson(state.person.id, false); return true;
    case 'person-more': state.person.changesShown = (state.person.changesShown || 20) + 50; renderPersonPanel(); return true;
    case 'pos-toggle': togglePosCard(el); return true;
    case 'enter-person': { const pid = el.getAttribute('data-person-id'); if (pid) openPerson(Number(pid) || pid); return true; }
    case 'person-open-related': { const pid = el.getAttribute('data-id'); if (pid) openPerson(Number(pid) || pid); return true; }
    case 'settings-save-auto': saveAutoSettings(); return true;
    case 'settings-save-export': saveExportSettings(); return true;
    case 'update-check': checkForUpdates(true); return true;
    case 'update-open': openUpdateModal(); return true;
    case 'update-skip': skipUpdateVersion(); return true;
    case 'update-download': runUpdateDownload(); return true;
    case 'update-apply': runUpdateApply(); return true;
    case 'reg-load-seed': loadSeedRegistry(el); return true;
    case 'open-folder': openFolder(el.getAttribute('data-kind') || 'data'); return true;
    case 'copy-diag': copyDiagnostics(); return true;
    case 'backup-create': createBackup(); return true;
    case 'clear-cache': clearCacheAction(); return true;
    case 'open-exports-folder': revealExport(''); return true;
    case 'help-open': openHelp(); return true;
    case 'export-scope':
      state.exp.scope = el.getAttribute('data-scope') === 'selected' ? 'selected' : 'all';
      state.exp.meta = null;
      renderModal();
      loadExportMeta();
      return true;
    case 'export-fmt': runExport(el.getAttribute('data-fmt')); return true;
    case 'export-clip': copyClipboard(el.getAttribute('data-kind')); return true;
    case 'export-print': doPrintRegistry(); return true;
    case 'export-reveal': revealExport(el.getAttribute('data-name') || ''); return true;
    case 'export-again': state.exp.state = 'idle'; state.exp.last = null; state.exp.error = null; renderModal(); return true;
    case 'export-open-folder': revealExport(''); return true;
    // sources slide-over
    case 'src-new': openSourceEditor(null); return true;
    case 'src-back': backToSourcesList(); return true;
    case 'src-save': saveEditor(); return true;
    case 'src-test': testEditor(); return true;
    case 'src-format': formatEditor(); return true;
    case 'src-edit': openSourceEditor(el.getAttribute('data-id')); return true;
    case 'src-dup': duplicateSource(el.getAttribute('data-id')); return true;
    case 'src-delete': deleteSource(el.getAttribute('data-id'), false); return true;
    case 'src-reset': deleteSource(el.getAttribute('data-id'), true); return true;
    case 'src-editor-reset': resetEditorToBuiltin(); return true;
    default: return false;
  }
}

function onDocumentClick(e) {
  const tg = e.target;
  if (!tg || !tg.closest) return;
  const root = $('#modal-root');
  if (root && !root.classList.contains('hidden') && tg === root) { closeModal(); return; }
  if (tg.id === 'person-backdrop') { closePerson(); return; }
  if (tg.id === 'sources-backdrop') { closeSources(); return; }
  if (tg.closest('#person-close')) { closePerson(); return; }
  if (tg.closest('#so-close')) { closeSources(); return; }
  if (tg.closest('#btn-lang')) { setLanguage(lang === 'uk' ? 'en' : 'uk', true); return; }
  if (tg.closest('[data-open-help]')) { openHelp(); return; }
  const actEl = tg.closest('[data-act]');
  if (actEl) {
    if (actEl.disabled) return;
    const handled = handleAction(actEl.getAttribute('data-act'), actEl);
    if (handled) return;
  }
  const pidEl = tg.closest('[data-person-id]');
  if (pidEl) {
    if (tg.closest('input, select, textarea, label')) return;
    const isOwnControl = (pidEl.tagName === 'BUTTON' || pidEl.tagName === 'A');
    if (!isOwnControl && tg.closest('button, a')) return;
    const pid = pidEl.getAttribute('data-person-id');
    if (pid) openPerson(Number(pid) || pid);
  }
}

function onDocumentSubmit(e) {
  const f = e.target;
  if (!f || !f.id) return;
  if (f.id === 'url-form') { e.preventDefault(); submitUrlCheck(); }
  else if (f.id === 'rel-form') { e.preventDefault(); saveRelatedModal(); }
}

function onDocumentInput(e) {
  const tg = e.target;
  if (!tg || !tg.id) return;
  const id = tg.id;
  if (id === 'reg-search') {
    const r = state.registry;
    r.q = tg.value || '';
    r.page = 1;
    regClearSelectionLocal();
    renderRegSelBar();
    debouncedRegFetch();
  } else if (id === 'hist-q') {
    state.hist.q = tg.value || '';
    state.hist.changesOffset = 0;
    debouncedLoadChanges();
  } else if (id === 'rel-search') {
    state.rel.q = tg.value || '';
    renderRelTable();
  } else if (id === 'src-search') {
    state.sourcesUi.query = tg.value || '';
    renderSrcList();
  } else if (id === 'rel-pep-search') {
    if (state.relModal) {
      state.relModal.pepQuery = tg.value || '';
      debouncedLoadRelPep(tg.value || '');
    }
  } else if (id === 'rel-name' || id === 'rel-relation' || id === 'rel-note' || id === 'rel-source-url') {
    if (state.relModal) syncRelModalFromDom();
  } else if (id === 'src-toml') {
    const ed = state.sourcesUi.editing;
    if (ed) { ed.toml = tg.value; state.sourcesUi.dirty = ed.toml !== ed.originalToml; }
  } else if (id === 'src-test-url') {
    const ed = state.sourcesUi.editing;
    if (ed) ed.testUrl = tg.value;
  }
}

function onDocumentChange(e) {
  const tg = e.target;
  if (!tg) return;
  if (tg.matches && tg.matches('input[data-snap-file]')) {
    const file = tg.files && tg.files[0];
    const sid = tg.getAttribute('data-snap-file') || SNAPSHOT_SOURCE_ID;
    // Reset the input so picking the same file again still fires `change`.
    tg.value = '';
    if (file) importSnapshotFile(file, sid);
    return;
  }
  const isSrcToggle = !!(tg.matches && tg.matches('input[data-src-act="toggle"]'));
  if (!tg.id && !isSrcToggle && !(tg.hasAttribute && tg.hasAttribute('data-reg-check'))) return;
  const id = tg.id || '';
  // related modal form controls
  if (tg.closest && tg.closest('#rel-form')) {
    if (id === 'rel-kind' && state.relModal) state.relModal.kind = tg.value === 'company' ? 'company' : 'person';
    else if (id === 'rel-pep' && state.relModal) state.relModal.person_id = tg.value || '';
    return;
  }
  // sources panel checkbox
  if (tg.matches && tg.matches('input[data-src-act="toggle"]')) {
    toggleSource(tg.getAttribute('data-id'), tg);
    return;
  }
  if (tg.hasAttribute && tg.hasAttribute('data-reg-check')) {
    regSetCheckbox(tg.getAttribute('data-reg-check'), !!tg.checked);
    return;
  }
  switch (id) {
    case 'reg-cat': state.registry.category = tg.value || ''; regFiltersChanged(); break;
    case 'reg-status': state.registry.status = tg.value || ''; regFiltersChanged(); break;
    case 'reg-source': state.registry.source = tg.value || ''; regFiltersChanged(); break;
    case 'reg-date': state.registry.dateRange = tg.value || ''; regFiltersChanged(); break;
    case 'reg-check-all': regSelectAll(!!tg.checked); break;
    case 'hist-action': state.hist.action = tg.value || ''; state.hist.changesOffset = 0; loadChanges(0); break;
    case 'rel-kind': state.rel.kind = tg.value || ''; renderRelTable(); break;
    case 'set-check-updates': {
      saveSettings({ check_updates: !!tg.checked }).then(() => {
        if (tg.checked) checkForUpdates(false);
        if (state.route === 'settings') renderSettingsData();
      });
      break;
    }
    case 'set-lang': setLanguage(tg.value === 'en' ? 'en' : 'uk', true); break;
    case 'set-theme': {
      const v = (tg.value === 'dark' || tg.value === 'light') ? tg.value : 'system';
      state.settings.theme = v;
      applyTheme();
      saveSettings({ theme: v });
      break;
    }
    case 'export-sep': {
      const v = tg.value;
      saveSettings({ csv_sep: v }).then(ok => { if (state.modal && state.modal.type === 'export') renderModal(); });
      break;
    }
    case 'src-test-refresh': {
      const ed = state.sourcesUi.editing;
      if (ed) ed.refresh = !!tg.checked;
      break;
    }
    default: break;
  }
}

function onDocumentKeydown(e) {
  const ae = document.activeElement;
  if ((e.key === 'Enter' || e.key === ' ') && ae && ae.classList && ae.classList.contains('pos-card') && ae.getAttribute('data-act') === 'pos-toggle') {
    e.preventDefault();
    ae.click();
    return;
  }
  if (e.key === 'Escape') {
    if (state.modal) { e.preventDefault(); closeModal(); return; }
    if (state.person.open) { e.preventDefault(); closePerson(); return; }
    if (state.sourcesUi.open) { e.preventDefault(); closeSources(); return; }
    return;
  }
  if (e.key === 'F1') {
    e.preventDefault();
    if (!state.modal) openHelp();
    return;
  }
  if (e.key === '/' && !e.ctrlKey && !e.metaKey && !e.altKey) {
    const a = document.activeElement;
    const typing = a && (a.tagName === 'INPUT' || a.tagName === 'TEXTAREA' || a.tagName === 'SELECT' || a.isContentEditable);
    if (!typing && !state.modal && !state.person.open && !state.sourcesUi.open && state.route === 'registry') {
      const s = $('#reg-search');
      if (s) { e.preventDefault(); s.focus(); s.select(); }
    }
  }
}

function bindGlobalEvents() {
  document.addEventListener('click', onDocumentClick);
  document.addEventListener('submit', onDocumentSubmit);
  document.addEventListener('input', onDocumentInput);
  document.addEventListener('change', onDocumentChange);
  document.addEventListener('keydown', onDocumentKeydown);
  window.addEventListener('hashchange', onHashChange);
}

function startHeartbeat() {
  const ping = async () => {
    let ok = false;
    try {
      const r = await fetch('/api/ping', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}' });
      ok = r.ok;
    } catch (e) { ok = false; }
    const was = state.offline;
    state.offline = !ok;
    if (was !== state.offline) {
      paintSync();
      if (ok) { loadRouteData(); watchSync(); }
    }
  };
  ping();
  setInterval(ping, 5000);
  document.addEventListener('visibilitychange', () => {
    if (!document.hidden) { ping(); watchSync(); }
  });
}

async function init() {
  bindGlobalEvents();
  try {
    const h = await api('/api/health');
    state.health = h;
    state.settings = Object.assign(defaultSettings(), h.settings || {});
    state.settingsLoaded = true;
    state.offline = false;
  } catch (e) {
    state.offline = true;
    toast(localizeError(e), 'err');
  }
  lang = state.settings.lang === 'en' ? 'en' : 'uk';
  applyTheme();
  const parsed = parseHash();
  if (!ROUTES.includes(parsed.route)) {
    try { history.replaceState(null, '', '#/dashboard'); } catch (e) { /* ignore */ }
    state.route = 'dashboard';
    state.routeQuery = {};
  } else {
    state.route = parsed.route;
    state.routeQuery = parsed.query || {};
  }
  if (state.route === 'history') state.hist.tab = state.routeQuery.tab === 'changes' ? 'changes' : 'runs';
  applyLangStatic();
  applyRouteUi();
  renderView();
  loadRouteData();
  initSyncState();
  startHeartbeat();
  loadSources();
  setTimeout(() => autoCheckUpdate(), 4000);
}

if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
else init();

})();
