//! Russian strings for the desktop (egui) build.
//!
//! Kept at the renderer boundary so labels from the desktop UI and shared core use the same
//! vocabulary. Unknown strings deliberately fall back to their English source.

use std::borrow::Cow;

pub fn translate<'a>(source: &'a str) -> Cow<'a, str> {
    if let Some(translated) = crate::language_packs::translate_override(source) {
        return translated;
    }
    let translated = match source {
        "2D Grid" => "Сетка 2D",
        "2D Guide visibility" => "Показать направляющую 2D",
        "3D Materials" => "Материалы 3D",
        "3D grain behaviour" => "Поведение текстуры в 3D",
        "3D painting with a finger" => "Рисование на 3D-модели пальцем",
        "3D preview" => "Предпросмотр 3D",
        "6B Pencil" => "Карандаш 6B",
        "A Randomise button in the brush studio sets the brush's settings at random. Cancel takes it back." => {
            "Кнопка «Случайно» в Студии кистей задаёт случайные параметры кисти. Отмена возвращает прежние настройки."
        }
        "A finger kept still on the canvas clears the layer" => "Неподвижное касание холста пальцем очищает слой",
        "A finger kept still on the canvas opens the copy and paste menu" => {
            "Неподвижное касание холста пальцем открывает меню копирования и вставки"
        }
        "A finger kept still on the canvas opens the quick menu" => {
            "Неподвижное касание холста пальцем открывает быстрое меню"
        }
        "A finger kept still on the canvas picks a colour" => "Неподвижное касание холста пальцем выбирает цвет",
        "A finger kept still picks the layer drawn there" => "Неподвижное касание пальцем выбирает слой под ним",
        "A finger on the canvas picks a colour" => "Касание холста пальцем выбирает цвет",
        "A finger opens the copy and paste menu while □ is held down" => {
            "Палец открывает меню копирования и вставки при удержании □"
        }
        "A finger opens the quick menu while □ is held down" => "Палец открывает быстрое меню при удержании □",
        "A finger paints a model; with □ held it turns it" => {
            "Палец рисует на модели, а при удержании □ поворачивает её"
        }
        "A finger picks a colour while □ is held down" => "Палец выбирает цвет при удержании □",
        "A finger picks the layer drawn there while □ is held down" => "Палец выбирает слой под ним при удержании □",
        "A finger touch opens the copy and paste menu" => "Касание пальцем открывает меню копирования и вставки",
        "A finger touch opens the quick menu" => "Касание пальцем открывает быстрое меню",
        "A finger touch picks the layer drawn there" => "Касание пальцем выбирает слой под ним",
        "A finger touch shows or hides the interface" => "Касание пальцем показывает или скрывает интерфейс",
        "A finger touch turns the last stroke into a shape" => "Касание пальцем преобразует последний мазок в фигуру",
        "A fitted canvas keeps clear of the top bar and the sidebar." => {
            "Вписанный холст не заходит под верхнюю и боковую панели."
        }
        "A floating bar of undo, redo, zoom, move and fit for one finger." => {
            "Плавающая панель отмены, повтора, масштабирования и перемещения для управления одним пальцем."
        }
        "A line along it" => "Линия вдоль контура",
        "A locked layer can’t be deleted. Unlock it first." => {
            "Заблокированный слой нельзя удалить. Сначала разблокируйте его."
        }
        "A message names the colour once it stops changing." => {
            "Когда цвет перестаёт меняться, приложение показывает его название."
        }
        "A picture tip" => "Графический наконечник",
        "A ribbon" => "Лента",
        "A sound as you draw: an eraser, pencil, pen, paintbrush, airbrush or spray can, by the brush. Import a recording for any of them. A brush can have its own in the Brush Studio." => {
            "Звук сопровождает рисование выбранной кистью: ластиком, карандашом, пером, кистью, аэрографом или распылителем. Для каждого инструмента можно импортировать собственную запись. Для каждой кисти можно задать отдельный звук в Студии кистей."
        }
        "A stroke that bends more than once snaps to a curve you can reshape: drag its points, tap one to make it a corner." => {
            "Мазок с несколькими изгибами превращается в кривую, которую можно менять: перетаскивайте точки или нажмите на точку, чтобы сделать её угловой."
        }
        "A tap lands where the finger first touched, even if it drifts before lifting." => {
            "Касание регистрируется в точке первого контакта, даже если палец немного смещается перед отрывом."
        }
        "A tap sets where it clones from." => "Коснитесь холста, чтобы выбрать источник клонирования.",
        "ACCESSIBILITY" => "СПЕЦИАЛЬНЫЕ ВОЗМОЖНОСТИ",
        "About" => "О программе",
        "About ProCraft" => "О ProCraft",
        "About this artwork" => "Об этой работе",
        "About this brush" => "О кисти",
        "Abstract" => "Абстракция",
        "Accessibility" => "Специальные возможности",
        "Across" => "Поперёк",
        "Acrylic" => "Акрил",
        "Action" => "Действие",
        "Actions" => "Действия",
        "Active" => "Активен",
        "Active color" => "Активный цвет",
        "Active palette" => "Активная палитра",
        "Actual size" => "Фактический размер",
        "Add" => "Добавить",
        "Add Frame" => "Добавить кадр",
        "Add Light" => "Добавить источник света",
        "Add Text" => "Добавить текст",
        "Add a grid layer" => "Добавить слой с сеткой",
        "Add a layer" => "Добавить слой",
        "Add a photo" => "Добавить фото",
        "Add text" => "Добавить текст",
        "Additive" => "Аддитивный",
        "Adds a layer with a grid on it in the brush's colour, its squares as far apart as you choose." => {
            "Добавляет слой с сеткой цвета кисти. Расстояние между линиями можно настроить."
        }
        "Adjust" => "Настроить",
        "Adjustments" => "Коррекция",
        "Advanced Mesh" => "Расширенная сетка",
        "Advanced cursor" => "Расширенный курсор",
        "Advanced cursor settings" => "Дополнительные настройки курсора",
        "Advanced settings" => "Дополнительные настройки",
        "Airbrush" => "Аэрограф",
        "Airbrush recording" => "Запись звука аэрографа",
        "Airbrushing" => "Аэрография",
        "All" => "Все",
        "Along" => "Вдоль",
        "Alpha Lock" => "Альфа-блокировка",
        "Alpha Lock off" => "Отключена альфа-блокировка",
        "Alpha Lock on" => "Включена альфа-блокировка",
        "Alpha Threshold" => "Порог альфа-канала",
        "Amount" => "Значение",
        "Amplitude" => "Амплитуда",
        "An artwork opens zoomed and turned as it was left." => {
            "Работа открывается с тем же масштабом и поворотом, с которыми вы её закрыли."
        }
        "Analogous" => "Аналогичная",
        "Angle" => "Угол",
        "Angle and crosshatching" => "Угол и перекрёстная штриховка",
        "Animated GIF" => "Анимированный GIF",
        "Animated HEVC" => "Анимированный HEVC",
        "Animated MP4" => "Анимированный MP4",
        "Animated PNG" => "Анимированный PNG",
        "Animation Assist" => "Помощник анимации",
        "Animation Assist's frame options get In-between: a frame drawn between a frame and the next, the drawings slid and faded between them. Tap again for more." => {
            "Добавляет промежуточные кадры между соседними. Изображения между ними плавно смещаются и растворяются. Нажмите ещё раз, чтобы добавить больше кадров."
        }
        "Anti Aliasing" => "Сглаживание",
        "Anti-aliasing" => "Сглаживание",
        "App Pressure Sensitivity" => "Чувствительность приложения к нажиму",
        "Apply" => "Применить",
        "Artifact" => "Артефакт",
        "Artistic" => "Художественные",
        "Aspect lock" => "Сохранять пропорции",
        "Assisted Drawing" => "Рисование по направляющим",
        "Assisted Reference" => "Вспомогательный референс",
        "Assisted layers" => "Слои с рисованием по направляющим",
        "Attack" => "Атака",
        "Aurora" => "Северное сияние",
        "Author" => "Автор",
        "Author (optional)" => "Автор (необязательно)",
        "Author photo" => "Фото автора",
        "Auto repeat" => "Автоповтор",
        "Automatic" => "Авто",
        "Automatic Full Screen" => "Автоматический полноэкранный режим",
        "Available color profiles" => "Доступные цветовые профили",
        "Azimuth" => "Азимут",
        "Azimuth and barrel roll" => "Азимут и вращение стилуса",
        "BUILT-IN" => "ВСТРОЕННЫЕ",
        "Back" => "Назад",
        "Back space" => "Удалить символ",
        "Back to libraries" => "К списку библиотек",
        "Back to the brush as it came" => "Восстановить исходные настройки кисти",
        "Background" => "Фон",
        "Background Color" => "Цвет фона",
        "Background color" => "Цвет фона",
        "Background hidden" => "Фон скрыт",
        "Backspace" => "Удалить",
        "Ballpoint" => "Шариковая ручка",
        "Bark" => "Кора",
        "Barrel roll" => "Вращение стилуса",
        "Baseline" => "Базовая линия",
        "Basic" => "Основной",
        "Basics" => "Основные",
        "Bicubic" => "Бикубическая",
        "Bilinear" => "Билинейная",
        "Billows" => "Волны",
        "Bleed" => "Растекание",
        "Bleeding Wash" => "Расплывающаяся заливка",
        "Blend mode" => "Режим наложения",
        "Blending" => "Смешивание",
        "Block Size" => "Размер блока",
        "Bloom" => "Свечение",
        "Blot" => "Клякса",
        "Blue" => "Синий",
        "Blue shift" => "Смещение синего",
        "Blunt" => "Тупой",
        "Blur" => "Размытие",
        "Blur jitter" => "Разброс размытия",
        "Bokeh" => "Боке",
        "Both" => "Оба",
        "Both ways" => "В обоих направлениях",
        "Brightness" => "Яркость",
        "Bristle Brush" => "Щетинная кисть",
        "Bristles" => "Щетинки",
        "Brush" => "Кисть",
        "Brush Cursor" => "Курсор кисти",
        "Brush Pen" => "Кистевая ручка",
        "Brush Studio" => "Студия кистей",
        "Brush behavior" => "Поведение кисти",
        "Brush cursor" => "Курсор кисти",
        "Brush cursor visibility" => "Видимость курсора кисти",
        "Brush libraries" => "Библиотеки кистей",
        "Brush library" => "Библиотека кистей",
        "Brush maker" => "Автор кисти",
        "Brush name" => "Название кисти",
        "Brush outline style" => "Стиль контура кисти",
        "Brush properties" => "Параметры кисти",
        "Brush randomiser" => "Случайные настройки кисти",
        "Brush scaling" => "Масштаб кисти",
        "Brush set" => "Набор кистей",
        "Brush sounds" => "Звуки кистей",
        "Brushes" => "Кисти",
        "Brushes will be added to the library when a canvas opens." => {
            "Кисти будут добавлены в библиотеку при открытии холста."
        }
        "Build up" => "Наращивание цвета",
        "Burn" => "Выгорание",
        "Burnt Stick" => "Обожжённая палочка",
        "Burnt edges" => "Обожжённые края",
        "Burnt edges mode" => "Режим обожжённых краёв",
        "By brush" => "Как у кисти",
        "CANVAS ORIENTATION MEMORY" => "ЗАПОМИНАНИЕ ОРИЕНТАЦИИ ХОЛСТА",
        "Calligraphy" => "Каллиграфия",
        "Can't keep the brushes" => "Не удалось сохранить кисти",
        "Can't share" => "Не удалось поделиться",
        "Cancel" => "Отмена",
        "Canvas" => "Холст",
        "Canvas Info" => "Сведения о холсте",
        "Canvas Orientation Memory" => "Запоминать ориентацию холста",
        "Canvas Texture" => "Текстура холста",
        "Canvas information" => "Сведения о холсте",
        "Canvas properties" => "Параметры холста",
        "Cards" => "Карточки",
        "Centimeters" => "Сантиметры",
        "Chalk" => "Мел",
        "Chalk Pencil" => "Меловой карандаш",
        "Change" => "Изменить",
        "Change Color H" => "Изменение оттенка (H)",
        "Change Color HSL S" => "Изменение насыщенности HSL",
        "Change Color HSV S" => "Изменение насыщенности HSV",
        "Change Color L" => "Изменение светлоты (L)",
        "Change Color V" => "Изменение яркости (V)",
        "Change color profile?" => "Изменить цветовой профиль?",
        "Change shortcuts" => "Изменить сочетания клавиш",
        "Changing the opacity of one of several picked layers changes them all to match." => {
            "Изменение непрозрачности одного выбранного слоя устанавливает такое же значение для всех выбранных слоёв."
        }
        "Channel" => "Канал",
        "Channels" => "Каналы",
        "Charcoal" => "Уголь",
        "Charcoal Block" => "Угольный брусок",
        "Charcoal Dust" => "Угольная пыль",
        "Charcoal Pencil" => "Угольный карандаш",
        "Charcoal Stick" => "Угольный мелок",
        "Charcoals" => "Уголь",
        "Charge" => "Насыщение кисти",
        "Chromatic Aberration" => "Хроматическая аберрация",
        "Chromatic aberration" => "Хроматическая аберрация",
        "Circles" => "Круги",
        "Circles' diameter" => "Диаметр кругов",
        "Classic" => "Классика",
        "Classic Normal Combine mode" => "Классический режим объединения Normal",
        "Classic filtering" => "Классическая фильтрация",
        "Classic taper" => "Классическое сужение",
        "Clear" => "Очистить",
        "Clear History" => "Очистить историю",
        "Clear Layer" => "Очистить слой",
        "Clear drawing pad" => "Очистить поле рисования",
        "Clear history" => "Очистить историю",
        "Clear layer" => "Очистить слой",
        "Clear of status bar and camera" => "Не заходить на строку состояния и вырез камеры",
        "Clear selection" => "Снять выделение",
        "Clear the signature" => "Очистить подпись",
        "Clears the layer" => "Очищает слой",
        "Clipboard" => "Буфер обмена",
        "Clipped" => "Обтравочная маска",
        "Clipping layers" => "Обтравочные слои",
        "Clipping mask" => "Обтравочная маска",
        "Clipping Mask" => "Обтравочная маска",
        "Clone" => "Штамп",
        "Close" => "Закрыть",
        "Clouds" => "Облака",
        "Color" => "Цвет",
        "Color Balance" => "Цветовой баланс",
        "Color Burn" => "Затемнение основы",
        "Color Description Notifications" => "Оповещения с названием цвета",
        "Color Dodge" => "Осветление основы",
        "Color Fill" => "Залив.",
        "Color balance" => "Цветовой баланс",
        "Color barrel roll" => "Цвет при вращении стилуса",
        "Color dynamics" => "Динамика цвета",
        "Color history" => "История цветов",
        "Color model" => "Цветовая модель",
        "Color models" => "Цветовые модели",
        "Color pressure" => "Цвет при нажиме",
        "Color profile" => "Цветовой профиль",
        "Color tilt" => "Цвет при наклоне",
        "ColorDrop" => "Заливка цветом",
        "ColorDrop fills by all layers" => "ColorDrop учитывает все слои",
        "ColorDrop fills up to the lines on every layer you see, and keeps out of gaps in your lines." => {
            "ColorDrop заполняет области до линий на всех видимых слоях и не выходит за пробелы между линиями."
        }
        "ColorDrop fills up to the lines on every layer you see, not only the current one." => {
            "ColorDrop заполняет область до линий на всех видимых слоях, а не только на текущем."
        }
        "ColorDrop gap closing" => "Закрытие пробелов ColorDrop",
        "ColorDrop tools" => "Инструменты ColorDrop",
        "Colorize" => "Раскрашивание",
        "Colors" => "Цвета",
        "Colour" => "Цвет",
        "Colour burn" => "Затемнение основы",
        "Colour dodge" => "Осветление основы",
        "Colour rate" => "Интенсивность окрашивания",
        "Colour triangle" => "Цветовой треугольник",
        "Coloured Pencil" => "Цветной карандаш",
        "Combine" => "Объединить",
        "Combine Mode" => "Режим объединения",
        "Combine down" => "Объединить с нижним слоем",
        "Combine Down" => "Объединить с нижним слоем",
        "Comic Ink" => "Комиксные чернила",
        "Comics" => "Комиксы",
        "Community language packs" => "Языковые пакеты сообщества",
        "Community translations" => "Переводы сообщества",
        "Compact" => "Компактный",
        "Complementary" => "Дополнительная",
        "Compressed Charcoal" => "Прессованный уголь",
        "Continue filling" => "Продолжить заливку",
        "Contrast" => "Контраст",
        "Conté" => "Карандаш Конте",
        "Copperplate" => "Медное перо",
        "Copy" => "Копировать",
        "Copy & Paste" => "Копирование и вставка",
        "Copy All" => "Копировать всё",
        "Copy canvas" => "Копировать холст",
        "Correction" => "Коррекция",
        "Could not read the selected file." => "Не удалось прочитать выбранный файл.",
        "Could not write the selected file." => "Не удалось записать выбранный файл.",
        "Couldn't save the file" => "Не удалось сохранить файл",
        "Count" => "Количество",
        "Count jitter" => "Разброс количества",
        "Coverage" => "Покрытие",
        "Create" => "Создать",
        "Create and edit" => "Создать и редактировать",
        "Create new brush" => "Создать кисть",
        "Create new library" => "Создать библиотеку",
        "Create new palette" => "Создать палитру",
        "Create new reset point" => "Создать новую точку сброса",
        "Create new set" => "Создать набор",
        "Create translation" => "Создать перевод",
        "Create, edit, import and export translations. Missing strings fall back to English." => {
            "Создавайте, редактируйте, импортируйте и экспортируйте переводы. Отсутствующие строки отображаются на английском."
        }
        "Creative" => "Творчество",
        "Crop & Resize" => "Обрезать и изменить размер",
        "Crop and Resize" => "Обрезка и изменение размера",
        "Crosshatching" => "Перекрёстная штриховка",
        "Crystals" => "Кристаллы",
        "Current color" => "Текущий цвет",
        "Current color profile" => "Текущий цветовой профиль",
        "Cursor outline" => "Контур курсора",
        "Curves" => "Кривые",
        "Curves opacity" => "Непрозрачность кривых",
        "Custom Canvas" => "Пользовательский холст",
        "Custom Input" => "Пользовательский ввод",
        "Custom Input Slowness" => "Сглаживание пользовательского ввода",
        "Customize QuickMenu" => "Настроить быстрое меню",
        "Customize QuickShape" => "Настроить автофигуру",
        "Customize assisted drawing" => "Настроить рисование с направляющими",
        "Customize clear layer" => "Настроить очистку слоя",
        "Customize copy & paste" => "Настроить копирование и вставку",
        "Customize erase" => "Настроить ластик",
        "Customize eyedropper" => "Настроить пипетку",
        "Customize full screen" => "Настроить полноэкранный режим",
        "Customize hover" => "Настроить наведение",
        "Customize icon" => "Настроить значок",
        "Customize layer select" => "Настроить выбор слоя",
        "Customize smudge" => "Настроить размазывание",
        "Cut" => "Вырезать",
        "Cut & Paste" => "Вырезать и вставить",
        "Cyan" => "Голубой",
        "DPI" => "Разрешение (DPI)",
        "DRAG AND DROP EXPORT" => "ЭКСПОРТ ПЕРЕТАСКИВАНИЕМ",
        "Dabs" => "Отпечатки",
        "Dabs Per Actual Radius" => "Отпечатков на фактический радиус",
        "Dabs Per Basic Radius" => "Отпечатков на базовый радиус",
        "Dabs per Second" => "Отпечатков в секунду",
        "Darken" => "Затемнение",
        "Darker Color" => "Более тёмный цвет",
        "Darkness" => "Затемнение",
        "Dashes" => "Штрихи",
        "Date created" => "Дата создания",
        "Date modified" => "Дата изменения",
        "Default" => "По умолчанию",
        "Deform" => "Деформация",
        "Delay" => "Задержка",
        "Delete" => "Удалить",
        "Delete 1 artwork?" => "Удалить 1 работу?",
        "Delete layer" => "Удалить слой",
        "Delete shared layer?" => "Удалить общий слой?",
        "Delete these brushes?" => "Удалить эти кисти?",
        "Delete these layers?" => "Удалить эти слои?",
        "Delete this brush?" => "Удалить эту кисть?",
        "Delete this library?" => "Удалить эту библиотеку?",
        "Delete this set and its brushes?" => "Удалить этот набор и все его кисти?",
        "Delete {count} artworks?" => "Удалить работы ({count})?",
        "Density" => "Плотность",
        "Depth" => "Глубина",
        "Depth jitter" => "Разброс глубины",
        "Depth minimum" => "Минимальная глубина",
        "Design" => "Дизайн",
        "Diameter" => "Диаметр",
        "Difference" => "Разница",
        "Digital" => "Цифровая живопись",
        "Dilution" => "Разбавление",
        "Dimensions" => "Размеры",
        "Dip Pen" => "Макательное перо",
        "Direction" => "Направление",
        "Direction Filter" => "Фильтр направления",
        "Directional" => "Направленный",
        "Disable Time-lapse" => "Отключить таймлапс",
        "Disable undo and redo gestures" => "Отключить жесты отмены и повтора",
        "Disabled" => "Отключено",
        "Disc" => "Диск",
        "Displace" => "Смещение",
        "Distance" => "Расстояние",
        "Distort" => "Искажение",
        "Distortion" => "Искажение",
        "Dither" => "Дизеринг",
        "Diverge" => "Расхождение",
        "Divide" => "Деление",
        "Don't change" => "Не изменять",
        "Done" => "Готово",
        "Dot Trail" => "След из точек",
        "Down" => "Вниз",
        "Drag" => "Перетаскивание",
        "Drag and Drop export" => "Экспорт перетаскиванием",
        "Draw and hold" => "Нарисовать и удерживать",
        "Drawing" => "Рисование",
        "Drawing Assist" => "Помощник рисования",
        "Drawing Guide" => "Направляющая",
        "Drawing Guides" => "Направляющие",
        "Drawing Pad" => "Поле рисования",
        "Drawing angle" => "Угол рисования",
        "Draws" => "Рисует",
        "Draws a line round what is on the layer, in place of it." => {
            "Создаёт обводку по контуру содержимого слоя вместо самого содержимого."
        }
        "Dry Brush" => "Сухая кисть",
        "Dry Ink" => "Сухие чернила",
        "Dry Wash" => "Сухая заливка",
        "Dulling" => "Снижение насыщенности",
        "Duplicate" => "Дублировать",
        "Duplicate layer" => "Дублировать слой",
        "Dyna" => "Динамическая кисть",
        "Dynamics" => "Динамика",
        "Each particle is the brush's tip (see Tip)." => {
            "Каждая частица использует наконечник кисти (см. «Наконечник»)."
        }
        "Early" => "Раннее срабатывание",
        "Earth" => "Земля",
        "Edge" => "Край",
        "Edit" => "Изменить",
        "Edit Drawing Guide" => "Изменить направляющую",
        "Edit lighting & environment" => "Настроить освещение и окружение",
        "Edit source" => "Изменить источник",
        "Edit style" => "Изменить стиль",
        "Editing" => "Редактирование",
        "Effects" => "Эффекты",
        "Elements" => "Элементы",
        "Ellipse" => "Эллипс",
        "Elliptical Dab Angle" => "Угол эллиптического отпечатка",
        "Elliptical Dab Ratio" => "Соотношение сторон эллиптического отпечатка",
        "Enabled" => "Включено",
        "English (source strings)" => "Английский (исходные строки)",
        "Environment" => "Окружение",
        "Erase" => "Ластик",
        "Eraser" => "Ластик",
        "Eraser Mode" => "Режим ластика",
        "Eraser recording" => "Запись звука ластика",
        "Erasing sound" => "Звук стирания",
        "Estimated pressure" => "Оценочный нажим",
        "Every gesture goes back to how the app starts out." => "Все жесты вернутся к исходным настройкам приложения.",
        "Exclusion" => "Исключение",
        "Expand" => "Расширение",
        "Export" => "Экспорт",
        "Export\nSettings" => "Экспорт\nНастройки",
        "Export time-lapse video" => "Экспортировать видео таймлапса",
        "Exporting" => "Экспорт",
        "Exposure" => "Экспозиция",
        "Expression" => "Выраженность",
        "Extract lines" => "Извлечение линий",
        "Eyedropper" => "Пипетка",
        "Eyedropper picks from layer" => "Пипетка выбирает цвет со слоя",
        "Fade" => "Затухание",
        "Fairy Dust" => "Волшебная пыль",
        "Fall off" => "Затухание",
        "Falling" => "Убывание",
        "Fan Brush" => "Веерная кисть",
        "Fat Cap" => "Широкий колпачок",
        "Feather" => "Растуш.",
        "Feather Airbrush" => "Аэрограф с мягким краем",
        "Feedback Sounds" => "Звуки интерфейса",
        "Felt Brush" => "Фетровая кисть",
        "Felt Tip" => "Фломастер",
        "Filbert" => "Овальная кисть",
        "Fill Layer" => "Заливочный слой",
        "Fill layer" => "Залить слой",
        "Filled as the stroke ends." => "Заливка выполняется в конце мазка.",
        "Fills a layer for you: a grid in the brush's colour, or paper behind the layer's paint." => {
            "Заполняет слой за вас: сеткой цветом кисти или текстурой бумаги позади рисунка на слое."
        }
        "Fills close gaps" => "Заливка закрывает пробелы",
        "Filter" => "Фильтр",
        "Filter: Blur." => "Фильтр: размытие.",
        "Filter: Gaussian blur." => "Фильтр: размытие по Гауссу.",
        "Filter: Unsharp mask." => "Фильтр: маска нерезкости.",
        "Filters for Adjustments: the lines of a scanned drawing kept off the paper, an outline, and colours held to a few flat steps." => {
            "Фильтры коррекции: удаление бумажного фона со сканированного рисунка, добавление обводки и упрощение цветов до нескольких сплошных тонов."
        }
        "Find" => "Найти",
        "Fine Detail" => "Мелкие детали",
        "Fine Liner" => "Тонкий линер",
        "Fine Mist" => "Мелкое распыление",
        "Fine Speed Gamma" => "Гамма точной скорости",
        "Fine Speed Slowness" => "Замедление точной скорости",
        "Finger strokes erase" => "Рисование пальцем стирает мазки",
        "Finger strokes erase while □ is held down" => "Палец стирает мазки при удержании □",
        "Finger strokes follow the drawing guide" => "Рисование пальцем следует направляющей",
        "Finger strokes follow the guide while □ is held down" => {
            "Рисование пальцем следует направляющей при удержании □"
        }
        "Finger strokes smudge" => "Рисование пальцем размазывает мазки",
        "Finger strokes smudge while □ is held down" => "Палец размазывает мазки при удержании □",
        "Fit Canvas" => "Вписать холст",
        "Fit Canvas Inside Interface" => "Вписывать холст в область интерфейса",
        "Fit canvas" => "Вписать холст",
        "Fit to Canvas" => "Вписать в холст",
        "Flare" => "Блик",
        "Flat Airbrush" => "Плоский аэрограф",
        "Flat Brush" => "Плоская кисть",
        "Flat Wash" => "Плоская заливка",
        "Flick" => "Брызги",
        "Flip Horizontal" => "Гориз.",
        "Flip Vertical" => "Вертик.",
        "Flip X" => "Отразить по X",
        "Flip Y" => "Отразить по Y",
        "Flip horizontal" => "Отразить по горизонтали",
        "Flip horizontally" => "Отразить по горизонтали",
        "Flip vertical" => "Отразить по вертикали",
        "Flip vertically" => "Отразить по вертикали",
        "Floating panels" => "Плавающие панели",
        "Flow" => "Поток",
        "Fog" => "Туман",
        "Foliage" => "Листва",
        "Follow size" => "Следовать за размером",
        "Follow stroke" => "Следовать за мазком",
        "Four fingers tapped clear the layer" => "Касание четырьмя пальцами очищает слой",
        "Four fingers tapped open or close the quick menu" => {
            "Касание четырьмя пальцами открывает или закрывает быстрое меню"
        }
        "Four fingers tapped open the copy and paste menu" => {
            "Касание четырьмя пальцами открывает меню копирования и вставки"
        }
        "Four fingers tapped show or hide the interface" => {
            "Касание четырьмя пальцами показывает или скрывает интерфейс"
        }
        "Four fingers tapped turn the last stroke into a shape" => {
            "Касание четырьмя пальцами преобразует последний мазок в фигуру"
        }
        "Four-finger tap" => "Касание четырьмя пальцами",
        "Frame" => "Кадр",
        "Frame options" => "Параметры кадра",
        "Frame {count}" => "Кадр {count}",
        "Frames per second" => "Кадров в секунду",
        "Freeform" => "Свободное",
        "Freehand" => "От руки",
        "Frequency" => "Частота",
        "Full Color" => "Полноцветный",
        "Full Screen" => "Полноэкранный режим",
        "Full screen" => "Полноэкранный режим",
        "Fur" => "Мех",
        "GIF" => "GIF",
        "Gallery" => "Галерея",
        "Gamma" => "Гамма",
        "Gap" => "Размер пробела",
        "Gaussian" => "Гауссовский",
        "Gaussian Blur" => "Размытие по Гауссу",
        "Gel Pen" => "Гелевая ручка",
        "General" => "Общие",
        "Gesture Controls" => "Управление жестами",
        "Gesture controls" => "Управление жестами",
        "Getting the canvas ready…" => "Подготовка холста…",
        "Glimmer" => "Мерцание",
        "Glitch" => "Глитч",
        "Glow" => "Свечение",
        "Good" => "Хорошее",
        "Good quality" => "Хорошее качество",
        "Gouache" => "Гуашь",
        "Gradation" => "Градация",
        "Grade" => "Градация",
        "Gradient" => "Градиент",
        "Gradient Library" => "Библиотека градиентов",
        "Gradient Map" => "Карта градиента",
        "Gradient map" => "Карта градиента",
        "Grain" => "Текстура",
        "Grain Source" => "Источник текстуры",
        "Grain behavior" => "Поведение текстуры",
        "Grain filtering" => "Фильтрация текстуры",
        "Grain follows camera" => "Текстура следует за камерой",
        "Grainy Airbrush" => "Текстурный аэрограф",
        "Grainy Blender" => "Текстурный смеситель",
        "Granulating Wash" => "Гранулирующая заливка",
        "Graphite" => "Графит",
        "Graphite Stick" => "Графитовый стержень",
        "Grass" => "Трава",
        "Gravity" => "Гравитация",
        "Green" => "Зелёный",
        "Green shift" => "Смещение зелёного",
        "Grid" => "Сетка",
        "Grid layer" => "Слой с сеткой",
        "Grid size" => "Размер сетки",
        "Grime" => "Грязь",
        "Gross Speed Gamma" => "Гамма общей скорости",
        "Gross Speed Slowness" => "Замедление общей скорости",
        "Group" => "Сгруппировать",
        "Grow" => "Увеличить",
        "Grunge" => "Гранж",
        "Guide Options" => "Параметры направляющих",
        "HB Pencil" => "Карандаш HB",
        "HSB" => "HSB",
        "Hair" => "Волосы",
        "Half to whole" => "От половины до полного",
        "Half-size" => "Половинный размер",
        "Halftone" => "Полутон",
        "Halo" => "Ореол",
        "Hard Airbrush" => "Жёсткий аэрограф",
        "Hard Light" => "Жёсткий свет",
        "Hard Mix" => "Жёсткое смешивание",
        "Hard Pastel" => "Твёрдая пастель",
        "Hard Spray" => "Жёсткое распыление",
        "Hard edge" => "Жёсткий край",
        "Hardness" => "Жёсткость",
        "Harmony" => "Гармония",
        "Hatching" => "Штриховка",
        "Hatching Pen" => "Штриховальное перо",
        "Heavy Glaze" => "Плотная глазурь",
        "Height" => "Высота",
        "Help" => "Справка",
        "Hexadecimal" => "Шестнадцатеричный код",
        "Hide Submesh" => "Скрыть подобъект",
        "Hide undo notices" => "Скрыть уведомления об отмене",
        "High contrast" => "Высокая контрастность",
        "Highlight" => "Света",
        "Highlights" => "Света",
        "History" => "История",
        "Holds each colour to a few flat steps." => {
            "Сокращает количество оттенков каждого цвета до нескольких уровней."
        }
        "Home" => "Главный экран",
        "Horizontal" => "Горизонтальная",
        "Hover" => "При наведении",
        "Hover fill" => "Заливка при наведении",
        "How far the pen moves before a brush's speed dynamics count it as fast." => {
            "Какое расстояние должен пройти стилус, чтобы динамика скорости кисти считала движение быстрым."
        }
        "Hue" => "Оттенок",
        "Hue ring around the triangle" => "Цветовое кольцо вокруг треугольника",
        "Hue, Saturation, Brightness" => "Тон, насыщенность, яркость",
        "INSTALLED PACKS" => "УСТАНОВЛЕННЫЕ ПАКЕТЫ",
        "Image Format" => "Формат изображения",
        "Image source options" => "Параметры источника изображения",
        "Impasto" => "Импасто",
        "Import" => "Импортировать",
        "Import .procraft-lang" => "Импортировать .procraft-lang",
        "Import Image" => "Импортировать изображение",
        "Import brushes" => "Импортировать кисти",
        "Import failed." => "Не удалось импортировать файл.",
        "Import from Files" => "Импортировать из файлов",
        "Improved filtering" => "Улучшенная фильтрация",
        "In-between" => "Промежуточный кадр",
        "Inches" => "Дюймы",
        "Industrial" => "Индустриальные",
        "Ink" => "Чернила",
        "Ink Bleed" => "Растекающиеся чернила",
        "Ink runs out" => "Чернила заканчиваются",
        "Inking" => "Контурная обводка",
        "Inks" => "Чернила",
        "Input style" => "Стиль ввода",
        "Insert a file" => "Вставить файл",
        "Insert a photo" => "Вставить фото",
        "Insert a private file" => "Вставить личный файл",
        "Insert a private photo" => "Вставить личное фото",
        "Intense Blending" => "Интенсивное смешивание",
        "Intense Glaze" => "Интенсивная глазурь",
        "Interface" => "Интерфейс",
        "Interface colour" => "Цвет интерфейса",
        "Interface size" => "Размер интерфейса",
        "Interpolation" => "Интерполяция",
        "Invert" => "Инверт.",
        "Inverted" => "Инвертировано",
        "Isometric" => "Изометрия",
        "Isometric Guide visibility" => "Показать изометрическую сетку",
        "It can't be brought back." => "Восстановить её будет невозможно.",
        "It goes back to its last reset point, or to how it came. It can't be undone." => {
            "Кисть вернётся к последней точке сброса или к исходным настройкам. Это действие нельзя отменить."
        }
        "Iterations" => "Итерации",
        "Its colours keep their values and look as the new profile shows them, in the time-lapse recording too." => {
            "Значения цветов сохранятся, но их отображение изменится в соответствии с новым профилем. Это также отразится на записи таймлапса."
        }
        "Its outline" => "Её контур",
        "Its own" => "Собственный",
        "Its sets and brushes go with it." => "Все её наборы и кисти также будут удалены.",
        "Its text can't be edited afterwards; you can paint on it." => {
            "После растрирования текст нельзя будет редактировать, но на нём можно рисовать."
        }
        "JPEG" => "JPEG",
        "Jitter" => "Разброс",
        "Jitter Lateral" => "Боковой разброс",
        "Jitter Linear" => "Линейный разброс",
        "Keep the colour" => "Сохранить цвет",
        "Keeps ColorDrop from running out through gaps in your lines, up to this wide." => {
            "Не позволяет заливке ColorDrop вытекать через пробелы в линиях заданной ширины."
        }
        "Keeps the dark lines of a scanned drawing and clears the paper, so you can colour under them." => {
            "Сохраняет тёмные линии отсканированного рисунка и убирает фон бумаги, чтобы можно было раскрашивать под ними."
        }
        "Kerning" => "Кернинг",
        "Keyboard shortcuts" => "Сочетания клавиш",
        "Krita brush presets and bundles drawn as Krita draws them: their tips, spacing, pen dynamics, textures and masking brushes, edited in a Krita brush studio of their own." => {
            "Наборы и пресеты кистей Krita отображаются так же, как в самой Krita: с наконечниками, интервалами, динамикой пера, текстурами и маскирующими кистями; для них предусмотрена отдельная студия кистей Krita."
        }
        "Krita brush studio" => "Студия кистей Krita",
        "Krita brushes" => "Кисти Krita",
        "Language code (e.g. es-ES)" => "Код языка (например, es-ES)",
        "Language pack" => "Языковой пакет",
        "Language packs" => "Языковые пакеты",
        "Late" => "Позднее срабатывание",
        "Layer Select" => "Выбор слоя",
        "Layer fills" => "Заливка слоёв",
        "Layer groups" => "Группы слоёв",
        "Layer is hidden" => "Слой скрыт",
        "Layer masks" => "Маски слоёв",
        "Layer opacity" => "Непрозрачность слоя",
        "Layer rasterized" => "Слой растрирован",
        "Layer tools" => "Инструменты слоёв",
        "Layer visibility" => "Видимость слоя",
        "Layer {count}" => "Слой {count}",
        "Layers" => "Слои",
        "Layers available" => "Доступно слоёв",
        "Layers used" => "Использовано слоёв",
        "Layers whose strokes stay strokes: drawn with any brush, then moved, restyled, cut or hidden as strokes, and filled by dropping a colour in them." => {
            "Слои, в которых мазки остаются отдельными мазками: их можно перемещать, менять стиль, вырезать, скрывать и заливать цветом."
        }
        "Lead Holder" => "Цанговый карандаш",
        "Leaves" => "Листья",
        "Length" => "Длина",
        "Lets you change which keys do what, and give keys to zooming, turning and panning the canvas: pick a shortcut and press the new keys." => {
            "Позволяет назначать клавиши для действий и задавать сочетания для масштабирования, поворота и перемещения холста: выберите действие и нажмите новые клавиши."
        }
        "Lets you change which keys do what: pick a shortcut and press the new keys." => {
            "Позволяет переназначать клавиши: выберите действие и нажмите новую комбинацию."
        }
        "Lettering" => "Леттеринг",
        "Letterpress" => "Высокая печать",
        "Library" => "Библиотека",
        "Licences" => "Лицензии",
        "Licenses" => "Лицензии",
        "Light Glaze" => "Лёгкая глазурь",
        "Light Interface" => "Светлый интерфейс",
        "Light Leak" => "Засветка",
        "Light Settings" => "Настройки света",
        "Light Trail" => "Световой след",
        "Light interface" => "Светлая тема",
        "Lighten" => "Осветление",
        "Lighter Color" => "Более светлый цвет",
        "Lighting Studio" => "Студия освещения",
        "Lightness" => "Светлота",
        "Lightning" => "Молния",
        "Line" => "Линия",
        "Line width" => "Толщина линии",
        "Linear Burn" => "Линейное затемнение",
        "Linear Light" => "Линейный свет",
        "Linear height" => "Линейная высота",
        "Lines" => "Линии",
        "Link" => "Связать",
        "Link tip sizes" => "Связать размеры наконечников",
        "Liquify" => "Пластика",
        "Liquify Mode" => "Режим пластики",
        "Litho Crayon" => "Литографский мелок",
        "Loading…" => "Загрузка…",
        "Locale" => "Локаль",
        "Lock" => "Заблокировать",
        "Lock mesh" => "Заблокировать сетку",
        "Locked" => "Заблокировано",
        "Locked layer selection" => "Выбор заблокированного слоя",
        "Lossless" => "Без потерь",
        "Low quality" => "Низкое качество",
        "Luminance" => "Светимость",
        "Luminance blending" => "Смешивание по яркости",
        "Luminosity" => "Свечение",
        "MP4" => "MP4",
        "Made by" => "Автор",
        "Made by " => "Автор: ",
        "Magenta" => "Пурпурный",
        "Magnetic" => "Магнитный режим",
        "Magnetics" => "Магнитное притяжение",
        "Magnetify" => "Магнитное притяжение",
        "Main screen" => "Главный экран",
        "Make a set with +, then brushes in it, or bring brushes in from your files." => {
            "Создайте набор кнопкой «+», затем добавьте в него кисти или импортируйте их из файлов."
        }
        "Makes the bars, panels and text bigger or smaller to suit your screen." => {
            "Изменяет размер панелей, панелей инструментов и текста под размер экрана."
        }
        "Marker" => "Маркер",
        "Markers" => "Маркеры",
        "Mask" => "Маска",
        "Mass" => "Масса",
        "Materials" => "Материалы",
        "Max" => "Макс.",
        "Max Resolution" => "Максимальное разрешение",
        "Maximum Layers" => "Максимальное количество слоёв",
        "Maximum Speed Distance" => "Порог скорости кисти",
        "Maximum layers" => "Максимальное количество слоёв",
        "Maximum opacity" => "Максимальная непрозрачность",
        "Maximum size" => "Максимальный размер",
        "Medium Airbrush" => "Аэрограф средней жёсткости",
        "Merge" => "Объединить",
        "Merge down" => "Объединить с нижним слоем",
        "Merge Down" => "Объединить с нижним слоем",
        "Metallic" => "Металличность",
        "Metallic Source" => "Источник металличности",
        "Midtones" => "Средние тона",
        "Millimeters" => "Миллиметры",
        "Min" => "Мин.",
        "Minimum opacity" => "Минимальная непрозрачность",
        "Minimum size" => "Минимальный размер",
        "Mirror" => "Отражение",
        "Mist" => "Туман",
        "Mix" => "Смешивание",
        "Momentum" => "Инерция",
        "Monoline" => "Моноширинная линия",
        "Mop Brush" => "Кисть-моп",
        "More" => "Ещё",
        "More Options" => "Дополнительные параметры",
        "More options" => "Доп. действия",
        "Motion Blur" => "Размытие в движении",
        "Motion Filtering" => "Фильтрация движения",
        "Motion Filtering Expression" => "Выраженность фильтрации движения",
        "Motion filtering" => "Фильтрация движения",
        "Move" => "Перемещение",
        "Move the canvas with one finger" => "Перемещать холст одним пальцем",
        "Movement" => "Смещение",
        "Moves where your strokes land, for a pen whose ink doesn't sit under its tip." => {
            "Смещает точку появления мазков, если перо рисует не прямо под наконечником."
        }
        "Moving" => "Движущаяся",
        "Multiply" => "Умножение",
        "MyPaint brush" => "Кисть MyPaint",
        "Name" => "Название",
        "Nature" => "Природа",
        "Nearer the next frame" => "Ближе к следующему кадру",
        "Nearest" => "Ближайшая",
        "Nearest Neighbor" => "Ближайший сосед",
        "Neon" => "Неон",
        "New" => "Создать",
        "New Canvas" => "Новый холст",
        "New Page" => "Новая страница",
        "New artworks don't record their time-lapse." => "Для новых работ не будет записываться таймлапс.",
        "New canvas" => "Новый холст",
        "New color" => "Новый цвет",
        "New from camera" => "Создать с камеры",
        "New from file" => "Создать из файла",
        "New from photos" => "Создать из фото",
        "New gradient" => "Новый градиент",
        "New layer" => "Новый слой",
        "New palette" => "Новая палитра",
        "New palette from a file" => "Создать палитру из файла",
        "New palette from a picture" => "Создать палитру из изображения",
        "New reset point?" => "Создать точку сброса?",
        "New translation" => "Новый перевод",
        "Newspaper" => "Газетный",
        "Next" => "Далее",
        "Next frame" => "Следующий кадр",
        "No Action" => "Нет действия",
        "No camera app is available." => "Приложение камеры недоступно.",
        "No custom packs yet. Create one or import a .procraft-lang file." => {
            "Пользовательских пакетов пока нет. Создайте новый или импортируйте файл .procraft-lang."
        }
        "No filtering" => "Без фильтрации",
        "No results" => "Ничего не найдено",
        "No room" => "Недостаточно места",
        "No sound" => "Без звука",
        "No space" => "Недостаточно места",
        "Noise" => "Шум",
        "None" => "Нет",
        "Normal" => "Обычный",
        "Nothing imported yet. Import a .procraft-plugin file to add one." => {
            "Пока ничего не импортировано. Импортируйте файл .procraft-plugin, чтобы добавить плагин."
        }
        "Now a plugin" => "Плагин добавлен",
        "OK" => "ОК",
        "Octaves" => "Октавы",
        "Off" => "Выкл.",
        "Offset By Random" => "Смещение по случайному значению",
        "Offset By Speed" => "Смещение по скорости",
        "Offset Print" => "Офсетная печать",
        "Offset by Speed Filter" => "Фильтр смещения по скорости",
        "Offset jitter" => "Разброс смещения",
        "Offset scale" => "Масштаб смещения",
        "Oil Paint" => "Масляная краска",
        "Oil Pastel" => "Масляная пастель",
        "Oil Stain" => "Масляное пятно",
        "Oils" => "Масляные краски",
        "Ok" => "ОК",
        "On" => "Вкл.",
        "One finger drags the canvas instead of painting; the pen still paints" => {
            "Один палец перемещает холст вместо рисования; перо продолжает рисовать"
        }
        "One finger paints as the pen does" => "Один палец рисует так же, как перо",
        "Onion skin" => "Калька",
        "Onion skin colors" => "Цвета кальки",
        "Opacity" => "Непрозрачность",
        "Opacity and flow" => "Непрозрачность и поток",
        "Opacity falls" => "Непрозрачность уменьшается",
        "Opacity of picked layers" => "Непрозрачность выбранных слоёв",
        "Opaque" => "Непрозрачность",
        "Opaque Linearize" => "Линеаризация непрозрачности",
        "Opaque Multiply" => "Умножение непрозрачности",
        "Open" => "Открыть",
        "Open Adjustments" => "Открыть коррекцию",
        "Open Color panel" => "Открыть панель цветов",
        "Open Layers" => "Открыть слои",
        "Open Layers panel" => "Открыть панель слоёв",
        "Opening…" => "Открытие…",
        "Opens or closes the eyedropper" => "Открывает или закрывает пипетку",
        "Opens or closes the quick menu" => "Открывает или закрывает быстрое меню",
        "Opens the copy and paste menu" => "Открывает меню копирования и вставки",
        "Opens the eyedropper" => "Открывает пипетку",
        "Opens the quick menu" => "Открывает быстрое меню",
        "Options" => "Параметры",
        "Organic" => "Органические",
        "Orient to screen" => "Ориентировать по экрану",
        "Outline" => "Обводка",
        "Overlay" => "Перекрытие",
        "Overlay Light" => "Наложение света",
        "PDF" => "PDF",
        "PDF quality" => "Качество PDF",
        "PNG" => "PNG",
        "PNG Files" => "Файлы PNG",
        "PSD" => "PSD",
        "Packs" => "Пакеты",
        "Page" => "Страница",
        "Page Assist" => "Помощник страниц",
        "Page options" => "Параметры страницы",
        "Paint" => "Рисование",
        "Paint through mesh" => "Рисовать сквозь сетку",
        "Paintbrush" => "Кисть",
        "Paintbrush recording" => "Запись звука кисти",
        "Painting" => "Живопись",
        "Painting mode" => "Режим рисования",
        "Painting with a finger" => "Рисование пальцем",
        "Painting with a panel open leaves it open. Its button on the top bar closes it." => {
            "Если рисовать с открытой панелью, она останется открытой. Закрыть её можно кнопкой на верхней панели."
        }
        "Paints" => "Краски",
        "Palette" => "Палитра",
        "Palette Knife" => "Мастихин",
        "Palettes" => "Палитры",
        "Panels" => "Панели",
        "Panels stay open" => "Не закрывать панели",
        "Paper" => "Бумага",
        "Paper texture" => "Текстура бумаги",
        "Particles" => "Частицы",
        "Paste" => "Вставить",
        "Paste Private" => "Вставить как приватный слой",
        "Paste into masks" => "Вставка в маски",
        "Paste into the mask" => "Вставить в маску",
        "Pastel Pencil" => "Пастельный карандаш",
        "Pastels" => "Пастель",
        "Pausing at the end of a stroke turns it into a shape" => "Пауза в конце мазка преобразует его в фигуру",
        "Pen" => "Перо",
        "Pen button" => "Кнопка пера",
        "Pen recording" => "Запись звука пера",
        "Pen second button" => "Вторая кнопка пера",
        "Pen strokes erase" => "Рисование пером стирает мазки",
        "Pen strokes erase while the pen button is held down" => "Перо стирает мазки при удержании кнопки пера",
        "Pen strokes erase while □ is held down" => "Перо стирает мазки при удержании □",
        "Pen strokes follow the drawing guide" => "Рисование пером следует направляющей",
        "Pen strokes follow the guide while □ is held down" => "Рисование пером следует направляющей при удержании □",
        "Pen strokes smudge" => "Рисование пером размазывает мазки",
        "Pen strokes smudge while □ is held down" => "Перо размазывает мазки при удержании □",
        "Pencil" => "Карандаш",
        "Pencil recording" => "Запись звука карандаша",
        "Pencils" => "Карандаши",
        "Pens" => "Перьевые ручки",
        "Per brush" => "Для каждой кисти",
        "Perspective" => "Перспектива",
        "Perspective Blur" => "Перспективное размытие",
        "Perspective Guide visibility" => "Показать перспективную сетку",
        "Photo" => "Фото",
        "Physical height" => "Физическая высота",
        "Physical width" => "Физическая ширина",
        "Pick a brush that came from a Krita file, then open its studio." => {
            "Выберите кисть из файла Krita и откройте её студию."
        }
        "Pick from the current layer" => "Выбирать цвет с текущего слоя",
        "Picked" => "Выбрано",
        "Picked layers take one opacity together, Paste can go into a mask, and the eyedropper can pick from the current layer alone." => {
            "Выбранные слои можно регулировать с общей непрозрачностью, вставлять изображение в маску и брать цвет пипеткой только с текущего слоя."
        }
        "Picker only in the floating window" => "Только палитра в плавающем окне",
        "Picking color from canvas" => "Выбор цвета с холста",
        "Picking color from reference" => "Выбор цвета с референса",
        "Picks the layer drawn under the pen" => "Выбирает слой под пером",
        "Pin" => "Закрепить",
        "Pin Light" => "Точечный свет",
        "Pinch" => "Сжатие",
        "Pinned" => "Закреплённые",
        "Pixel" => "Пиксели",
        "Pixel Checker" => "Пиксельная шахматка",
        "Pixel Line" => "Пиксельная линия",
        "Pixel Round" => "Круглая пиксельная кисть",
        "Pixel Spray" => "Пиксельный спрей",
        "Pixel height" => "Высота в пикселях",
        "Pixel width" => "Ширина в пикселях",
        "Pixels" => "Пиксели",
        "Plugin" => "Плагин",
        "Plugins" => "Плагины",
        "Pointed Nib" => "Заострённое перо",
        "Pop Dots" => "Растровые точки",
        "Popovers and menus" => "Всплывающие окна и меню",
        "Positional" => "По положению",
        "Posterise" => "Постеризация",
        "Posterization Levels" => "Уровни постеризации",
        "Posterize" => "Постеризация",
        "Preferred file format" => "Предпочтительный формат файла",
        "Preferred image format" => "Предпочтительный формат изображения",
        "Prefs" => "Настройки",
        "Pressure" => "Нажим",
        "Pressure & Smoothing" => "Нажим и сглаживание",
        "Pressure Gain" => "Усиление нажима",
        "Pressure Minimum" => "Минимальный нажим",
        "Pressure Roundness" => "Округлость по нажиму",
        "Pressure Scale" => "Масштаб нажима",
        "Pressure and Smoothing" => "Нажим и сглаживание",
        "Pressure taper" => "Сужение по нажиму",
        "Preview" => "Предпросмотр",
        "Preview properties" => "Параметры предпросмотра",
        "Preview render" => "Отображение предпросмотра",
        "Preview size" => "Размер предпросмотра",
        "Previous brush" => "Предыдущая кисть",
        "Previous color" => "Предыдущий цвет",
        "Previous frame" => "Предыдущий кадр",
        "ProCraft" => "ProCraft",
        "Project canvas" => "Проецировать холст",
        "Properties" => "Свойства",
        "Proportional" => "Сохранять пропорции",
        "Pull" => "Вытягивание",
        "Purge Video?" => "Удалить записанное видео?",
        "Push" => "Сдвиг",
        "Puts paper behind the layer's paint: a warm white with a grain of fibres. On an empty layer at the bottom, it's paper under your drawing." => {
            "Добавляет под рисунок текстуру бумаги: тёплый белый фон с волокнистой фактурой. На пустом нижнем слое она служит бумагой под рисунком."
        }
        "Quadrant" => "Квадрант",
        "Quick brush" => "Быстрая кисть",
        "QuickMenu" => "Быстрое меню",
        "QuickMenu {count}" => "Быстрое меню {count}",
        "QuickShape" => "Автофигура",
        "QuickShape curves" => "Кривые автофигуры",
        "QuickShape stroke" => "Обводка автофигуры",
        "Radial" => "Радиальная",
        "Radial symmetry makes as many parts as you choose, not only eight." => {
            "Позволяет задать количество сегментов радиальной симметрии, а не ограничиваться восемью."
        }
        "Radial symmetry segments" => "Сегменты радиальной симметрии",
        "Radius" => "Радиус",
        "Radius Logarithmic" => "Логарифмический радиус",
        "Radius and colour" => "Радиус и цвет",
        "Radius by Random" => "Случайный радиус",
        "Random" => "Случайно",
        "Randomise" => "Случайно",
        "Randomized" => "Случайное изменение",
        "Randomness" => "Случайность",
        "Rapid undo delay" => "Задержка при быстром откате",
        "Rasterize this text layer?" => "Растрировать этот текстовый слой?",
        "Ratio" => "Соотношение",
        "Recent" => "Недавние",
        "Recolor" => "Перекрасить",
        "Reconstruct" => "Восстановить",
        "Rectangle" => "Прямоуг.",
        "Red" => "Красный",
        "Red shift" => "Смещение красного",
        "Redo" => "Повторить",
        "Reference" => "Референс",
        "Relative to canvas" => "Относительно холста",
        "Relative to screen" => "Относительно экрана",
        "Relative to stroke" => "Относительно штриха",
        "Remove" => "Убрать",
        "Rename" => "Переименовать",
        "Rendering" => "Рендеринг",
        "Rendering mode" => "Режим отрисовки",
        "Replace Material Map Content" => "Заменить содержимое карты материала",
        "Reset" => "Сбросить",
        "Reset all" => "Сбросить всё",
        "Reset all brush settings" => "Сбросить все настройки кисти",
        "Reset brush" => "Сбросить кисть",
        "Reset gesture controls?" => "Сбросить управление жестами?",
        "Reset this brush?" => "Сбросить эту кисть?",
        "Reset to defaults" => "Сбросить настройки",
        "Resetting the brush will bring it back to how it is now. It can't be undone." => {
            "Сброс сохранит текущее состояние кисти как исходное. Это действие нельзя отменить."
        }
        "Restore default library" => "Восстановить исходную библиотеку",
        "Restore example palettes" => "Восстановить примеры палитр",
        "Retouch" => "Ретушь",
        "Retro" => "Ретро",
        "Ridges" => "Гребни",
        "Rigger" => "Кисть-лайнер",
        "Right-hand interface" => "Интерфейс для правой руки",
        "Rivets" => "Заклёпки",
        "Rotate" => "Повернуть",
        "Rotate 45°" => "Повернуть на 45°",
        "Rotate with pinch zoom" => "Поворачивать холст при масштабировании двумя пальцами",
        "Rotation" => "Поворот",
        "Rotational Symmetry" => "Вращательная симметрия",
        "Rough Ink" => "Фактурные чернила",
        "Roughness" => "Шероховатость",
        "Roughness Source" => "Источник шероховатости",
        "Round Brush" => "Круглая кисть",
        "Round Pen" => "Круглое перо",
        "Round Wash" => "Круглая заливка",
        "Roundness" => "Округлость",
        "Roundness Horizontal Jitter" => "Разброс горизонтальной округлости",
        "Roundness Vertical Jitter" => "Разброс вертикальной округлости",
        "Rubbing three fingers back and forth clears the layer" => {
            "Проведение тремя пальцами вперёд-назад очищает слой"
        }
        "Sable" => "Кисть из колонка",
        "Salt" => "Соль",
        "Saturation" => "Насыщенность",
        "Saturation falls" => "Насыщенность уменьшается",
        "Save" => "Сохранить",
        "Save & Load" => "Сохр.",
        "Save As" => "Сохранить как",
        "Save new selection" => "Сохранить новое выделение",
        "Save selection" => "Сохранить выделение",
        "Saving…" => "Сохранение…",
        "Scale" => "Масштаб",
        "Scatter" => "Разброс",
        "Scatter and mirror" => "Разброс и отражение",
        "Scratchy Pen" => "Шероховатое перо",
        "Screen" => "Экран",
        "Screen Print" => "Шелкография",
        "Screen Size" => "Размер экрана",
        "Script Brush" => "Каллиграфическая кисть",
        "Scrub" => "Проведение тремя пальцами",
        "Scumble" => "Скрамблинг",
        "Search" => "Поиск",
        "Search Library" => "Поиск в библиотеке",
        "Search source strings" => "Поиск исходных строк",
        "Search source text" => "Поиск исходного текста",
        "Secondary Color" => "Дополнительный цвет",
        "Secondary color" => "Дополнительный цвет",
        "Segments" => "Сегменты",
        "Select" => "Выбрать",
        "Select All" => "Выделить всё",
        "Select brush" => "Выбрать кисть",
        "Select layer contents" => "Выделить содержимое слоя",
        "Selection" => "Выделение",
        "Selection Threshold" => "Порог выделения",
        "Selection mask visibility" => "Видимость маски выделения",
        "Selection tool" => "Инструмент выделения",
        "Selection {count}" => "Выделение {count}",
        "Selections" => "Сохранённые выделения",
        "Selections take masks" => "Выделение захватывает маски",
        "Selections take touching strokes" => "Выделение захватывает соприкасающиеся мазки",
        "Separation" => "Интервал",
        "Separation and thickness" => "Интервал и толщина",
        "Sepia Wash" => "Сепийная заливка",
        "Set as active" => "Сделать активной",
        "Settings" => "Настройки",
        "Shade" => "Тень",
        "Shading Pencil" => "Карандаш для теней",
        "Shadow" => "Тени",
        "Shadows" => "Тени",
        "Shape" => "Форма",
        "Shape Source" => "Источник формы",
        "Shape dynamics" => "Динамика формы",
        "Shape filtering" => "Фильтрация формы",
        "Shape properties" => "Параметры формы",
        "Share" => "Поделиться",
        "Share Image" => "Поделиться изображением",
        "Share Layers" => "Поделиться слоями",
        "Share Model" => "Поделиться моделью",
        "Share Textures" => "Поделиться текстурами",
        "Share log" => "Поделиться журналом",
        "Shared Reference" => "Общий референс",
        "Sharp" => "Острый",
        "Sharpen" => "Резкость",
        "Shear" => "Сдвиг",
        "Show" => "Показать",
        "Show 2D texture" => "Показать 2D-текстуру",
        "Show Environment" => "Показывать окружение",
        "Show Submesh" => "Показать подобъект",
        "Show both" => "В обоих случаях",
        "Show the interface" => "Показать интерфейс",
        "Show while hovering" => "При наведении",
        "Show while painting" => "Во время рисования",
        "Shows or hides the interface" => "Показывает или скрывает интерфейс",
        "Shrink" => "Уменьшить",
        "Side bar" => "Боковая панель",
        "Sign here" => "Подпись",
        "Signal" => "Сигнал",
        "Simplified Undos" => "Объединять отмену коррекции",
        "Single Touch Gestures Companion" => "Панель управления одним касанием",
        "Single touch move" => "Перемещение одним касанием",
        "Single touch zoom" => "Масштабирование одним касанием",
        "Size" => "Размер",
        "Size & Opacity sidebar" => "Панель размера и непрозрачности",
        "Size and opacity" => "Размер и непрозрачность",
        "Size compression" => "Сжатие размера",
        "Size parts separately" => "Изменять размер отдельных элементов",
        "Sketch" => "Эскиз",
        "Sketch Pen" => "Перо для набросков",
        "Sketching" => "Наброски",
        "Skinny Cap" => "Узкий колпачок",
        "Slide the drawings" => "Смещение рисунков",
        "Slow Tracking" => "Медленное отслеживание",
        "Slow tracking per dab" => "Медленное отслеживание для каждого отпечатка",
        "Smearing" => "Размазывание",
        "Smoke" => "Дым",
        "Smoke Puff" => "Клуб дыма",
        "Smooth" => "Сглаживание",
        "Smoothing" => "Сглаживание",
        "Smoothing threshold" => "Порог сглаживания",
        "Smudge" => "Размазывание",
        "Smudge Bucket" => "Накопление размазывания",
        "Smudge Length" => "Длина размазывания",
        "Smudge Length Multiplier" => "Множитель длины размазывания",
        "Smudge Pull" => "Сила размазывания",
        "Smudge Radius Log" => "Логарифмический радиус размазывания",
        "Smudge Transparency" => "Прозрачность размазывания",
        "Smudge nudges strokes" => "Размазывание сдвигает мазки",
        "Smudge radius" => "Радиус размазывания",
        "Smudged Charcoal" => "Размазанный уголь",
        "Snap To Pixel" => "Привязка к пикселям",
        "Snapping" => "Привязка",
        "Snow" => "Снег",
        "Soft Airbrush" => "Мягкий аэрограф",
        "Soft Blender" => "Мягкий смеситель",
        "Soft Charcoal" => "Мягкий уголь",
        "Soft Glow" => "Мягкое свечение",
        "Soft Light" => "Мягкий свет",
        "Soft Pastel" => "Мягкая пастель",
        "Soft Pencil" => "Мягкий карандаш",
        "Soft mask" => "Мягкая маска",
        "Soft rise" => "Мягкое нарастание",
        "Softness" => "Мягкость",
        "Solo visibility" => "Изолировать слой",
        "Sound" => "Звук",
        "Sound when erasing" => "Звук при стирании",
        "Sounds" => "Звуки",
        "Source" => "Источник",
        "Source Library" => "Библиотека источников",
        "Spacing" => "Интервал",
        "Spacing Jitter" => "Разброс интервала",
        "Sparkle" => "Искры",
        "Speckles" => "Крапинки",
        "Speed" => "Скорость",
        "Speed Lines" => "Линии скорости",
        "Speed amount" => "Величина влияния скорости",
        "Spikes" => "Шипы",
        "Splash" => "Брызги",
        "Splatter Can" => "Баллончик с брызгами",
        "Split Complementary" => "Раздельно-комплементарная",
        "Spray Can" => "Баллончик",
        "Spray Paint" => "Аэрозоль",
        "Spray area" => "Область распыления",
        "Spray can" => "Распылитель",
        "Spray can recording" => "Запись звука распылителя",
        "Spray shape (off: the brush tip)" => "Форма распыления (выключено: наконечник кисти)",
        "Spraypaints" => "Аэрозольные краски",
        "Stabilization" => "Стабилизация",
        "Stack" => "Стопка",
        "Stamp color jitter" => "Разброс цвета отпечатка",
        "Start Gallery Recovery" => "Запустить восстановление галереи",
        "Statistics" => "Статистика",
        "Steps" => "Количество уровней",
        "Stipple Airbrush" => "Точечный аэрограф",
        "Straight" => "Прямая",
        "StreamLine" => "Сглаживание линии",
        "Street Art" => "Уличное искусство",
        "Strength" => "Сила",
        "Stroke" => "Мазок",
        "Stroke Duration log" => "Логарифм длительности мазка",
        "Stroke Holdtime" => "Время удержания мазка",
        "Stroke Threshold" => "Порог мазка",
        "Stroke color jitter" => "Случайное изменение цвета мазка",
        "Stroke path" => "Траектория штриха",
        "Stroke properties" => "Параметры штриха",
        "Strokes made in an adjustment undo together once it is left." => {
            "Все мазки, сделанные в режиме коррекции, отменяются одним действием после выхода из него."
        }
        "Strong rise" => "Сильное нарастание",
        "Studio Ink" => "Студийные чернила",
        "Studio quality" => "Студийное качество",
        "Stylus" => "Стилус",
        "Subtract" => "Вычитание",
        "Symmetry" => "Симметрия",
        "Symmetry Guide visibility" => "Показать симметрию",
        "TIFF" => "TIFF",
        "Take a photo" => "Сделать фото",
        "Take a private photo" => "Сделать личное фото",
        "Tangent tilt" => "Наклон по касательной",
        "Tap + to start a new canvas" => "Нажмите «+», чтобы создать холст",
        "Tap Assistance - Initial Touch Location Support" => "Коррекция начальной точки касания",
        "Tap to create vanishing points" => "Коснитесь, чтобы создать точки схода",
        "Tap □" => "Касание □",
        "Taper" => "Сужение",
        "Taper properties" => "Параметры сужения",
        "Technical Pencil" => "Технический карандаш",
        "Tempera" => "Темпера",
        "Tetradic" => "Тетрадная",
        "Text" => "Текст",
        "Text rasterized" => "Текст растрирован",
        "Texture" => "Текстура",
        "Textures" => "Текстуры",
        "Texturing" => "Текстурирование",
        "Texturized" => "Текстурированная",
        "The blue of what's chosen and switched on, in a colour of your own." => {
            "Позволяет выбрать собственный цвет для выделенных элементов и включённых переключателей."
        }
        "The brush library couldn't be kept. The disk may be full: brushes brought in or changed since are lost when ProCraft closes, unless some room is made." => {
            "Не удалось сохранить библиотеку кистей. Возможно, на диске закончилось место: добавленные или изменённые кисти будут потеряны после закрытия ProCraft, если не освободить место."
        }
        "The colour panel's Classic tab picks saturation and brightness in a triangle instead of a square, with the hue on a ring round it if you like." => {
            "На вкладке «Классика» насыщенность и яркость выбираются в треугольнике вместо квадрата; при желании вокруг него можно включить кольцо оттенков."
        }
        "The colour panel's Classic tab picks saturation and brightness in a triangle instead of a square." => {
            "На вкладке «Классическая» панели цвета насыщенность и яркость выбираются в треугольнике, а не в квадрате."
        }
        "The eyedropper picks from the current layer alone, not the whole canvas." => {
            "Пипетка берёт цвет только с текущего слоя, а не со всего холста."
        }
        "The interface steps aside while you paint" => "Интерфейс автоматически скрывается во время рисования",
        "The interface to suit you: its size, part by part if you like, and colour, undo and redo without their notice, and panels that stay open." => {
            "Настройте интерфейс под себя: общий размер или размер отдельных частей, цвет, скрытие уведомлений об отмене и повторе, а также постоянно открытые панели."
        }
        "The pair becomes two brushes again, side by side in the set. It can't be undone." => {
            "Кисти снова станут двумя отдельными кистями в наборе. Это действие нельзя отменить."
        }
        "The pen opens the copy and paste menu while □ is held down" => {
            "Перо открывает меню копирования и вставки при удержании □"
        }
        "The pen opens the quick menu while □ is held down" => "Перо открывает быстрое меню при удержании □",
        "The pen picks a colour while □ is held down" => "Перо выбирает цвет при удержании □",
        "The pen picks the layer drawn there while □ is held down" => "Перо выбирает слой под ним при удержании □",
        "The photo couldn't be kept." => "Не удалось сохранить фотографию.",
        "The signature couldn't be kept." => "Не удалось сохранить подпись.",
        "The video recorded so far will be deleted.\nIt can't be brought back." => {
            "Записанное видео будет удалено.\nВосстановить его будет невозможно."
        }
        "Thick Liner" => "Толстый линер",
        "Thickness" => "Толщина",
        "This brush's tip can't be read." => "Не удалось прочитать наконечник этой кисти.",
        "This can't be undone." => "Это действие нельзя отменить.",
        "This canvas holds at most" => "Холст поддерживает не более",
        "This couldn't be removed." => "Не удалось удалить.",
        "This file could not be read." => "Не удалось прочитать этот файл.",
        "This library has no brushes yet" => "В этой библиотеке пока нет кистей",
        "This picture can't be opened." => "Не удалось открыть это изображение.",
        "This picture can't be read." => "Не удалось прочитать это изображение.",
        "This sound couldn't be used. On the computer, pick a WAV file." => {
            "Не удалось использовать этот звук. Выберите WAV-файл на компьютере."
        }
        "Those meshes aren't in the same texture set" => "Эти сетки не входят в один набор текстур.",
        "Three fingers swiped down clear the layer" => "Смахивание вниз тремя пальцами очищает слой",
        "Three fingers swiped down open the copy and paste menu" => {
            "Смахивание вниз тремя пальцами открывает меню копирования и вставки"
        }
        "Three fingers swiped down open the quick menu" => "Смахивание вниз тремя пальцами открывает быстрое меню",
        "Three fingers swiped down show or hide the interface" => {
            "Смахивание вниз тремя пальцами показывает или скрывает интерфейс"
        }
        "Three fingers swiped down turn the last stroke into a shape" => {
            "Смахивание вниз тремя пальцами преобразует последний мазок в фигуру"
        }
        "Three-finger swipe" => "Смахивание тремя пальцами",
        "Threshold" => "Порог",
        "Threshold Amount" => "Величина порога",
        "Tight Airbrush" => "Узкий аэрограф",
        "Tilt" => "Наклон",
        "Tilt angle" => "Угол наклона",
        "Tilt roundness" => "Округлость по наклону",
        "Time-lapse" => "Таймлапс",
        "Time-lapse Recording" => "Запись таймлапса",
        "Time-lapse Replay" => "Просмотр таймлапса",
        "Time-lapse settings" => "Настройки таймлапса",
        "Tint" => "Оттенок",
        "Tip" => "Наконечник",
        "Tip Attachment" => "Крепление наконечника",
        "Tip animation" => "Анимация наконечника",
        "Top bar" => "Верхняя панель",
        "Total file size" => "Общий размер файла",
        "Total strokes made" => "Всего мазков",
        "Touch" => "Касание",
        "Touch and hold" => "Нажатие и удержание",
        "Touch only" => "Только касание",
        "Touch position offset" => "Смещение точки касания",
        "Touch properties" => "Параметры касания",
        "Touch taper" => "Сужение при касании",
        "Touchups" => "Ретушь",
        "Tracked time" => "Время работы",
        "Tracking" => "Межбуквенный интервал",
        "Tracking Noise" => "Шум отслеживания",
        "Transform" => "Трансформация",
        "Transform tool" => "Инструмент трансформации",
        "Transition" => "Переход",
        "Translate English source strings. Empty values use English fallback." => {
            "Переводите английские исходные строки. Пустые значения используют английский оригинал."
        }
        "Translate the English source below. Leave a field empty to use English fallback." => {
            "Переведите английский исходный текст. Пустое поле означает использование английского оригинала."
        }
        "Translation" => "Перевод",
        "Transparency" => "Прозрачность",
        "Triadic" => "Триадная",
        "Triangle in Classic" => "Треугольник в режиме «Классика»",
        "Turbulence" => "Турбулентность",
        "Turn" => "Поворот",
        "Turn and squash" => "Поворот и сжатие",
        "Turn off" => "Выключить",
        "Turn on" => "Включить",
        "Turns drawing assist on or off for this layer" => "Включает или выключает помощник рисования для этого слоя",
        "Turns the last stroke into a shape" => "Преобразует последний мазок в фигуру",
        "Tweening" => "Промежуточные кадры",
        "Twirl Left" => "Завихрение влево",
        "Twirl Right" => "Завихрение вправо",
        "Two fingers turn the canvas as they zoom it" => "Два пальца поворачивают и масштабируют холст",
        "Two- and three-finger taps leave the history alone" => {
            "Касания двумя и тремя пальцами не изменяют историю действий"
        }
        "Uncombine" => "Разъединить",
        "Uncombine these brushes?" => "Разъединить эти кисти?",
        "Underline" => "Подчёркивание",
        "Undo" => "Отменить",
        "Undo and redo go by without the notice at the top that names what they took back." => {
            "При отмене и повторе действий сверху не появляется уведомление с названием действия."
        }
        "Undo brings them back." => "Отмена действия восстановит их.",
        "Undo, redo, tools and panels click as they are used." => {
            "При использовании отмены, повтора, инструментов и панелей воспроизводятся щелчки."
        }
        "Uniform" => "Равномерное",
        "Uniform Blending" => "Равномерное смешивание",
        "Uniformed Glaze" => "Равномерная глазурь",
        "Unlock" => "Разблокировать",
        "Unlock mesh" => "Разблокировать сетку",
        "Unpin" => "Открепить",
        "Unsupported model features" => "Неподдерживаемые функции модели",
        "Untitled Artwork" => "Работа без названия",
        "Untitled Brush" => "Кисть без названия",
        "Untitled Canvas" => "Холст без названия",
        "Untitled Set" => "Набор без названия",
        "Untitled library" => "Библиотека без названия",
        "Use stamp preview" => "Предпросмотр отпечатка",
        "Use the 64-bit version" => "Используйте 64-разрядную версию",
        "Value" => "Значение",
        "Vector layer" => "Векторный слой",
        "Vector layers" => "Векторные слои",
        "Velocity" => "Скорость",
        "Version" => "Версия",
        "Vertical" => "Вертикальная",
        "Video" => "Видео",
        "Video codec" => "Видеокодек",
        "Video file size" => "Размер видеофайла",
        "Video length" => "Длительность видео",
        "Video quality" => "Качество видео",
        "Video resolution" => "Разрешение видео",
        "Video settings" => "Настройки видео",
        "View in AR" => "Просмотр в дополненной реальности",
        "Vine Charcoal" => "Виноградный уголь",
        "Vintage" => "Винтаж",
        "Vivid Light" => "Яркий свет",
        "Volume" => "Громкость",
        "Warmth" => "Теплота",
        "Warp" => "Деформация",
        "Wash" => "Размывка",
        "Water" => "Вода",
        "Watercolors" => "Акварель",
        "Watercolour" => "Акварель",
        "Wave" => "Волна",
        "Wax Crayon" => "Восковой мелок",
        "Web Ready" => "Для веба",
        "Wet Mix" => "Смешивание красок",
        "Wet Wash" => "Влажная заливка",
        "Wet edges" => "Влажные края",
        "Wet mix" => "Смешивание красок",
        "Wetness jitter" => "Разброс влажности",
        "While the pen hovers, drag a finger for opacity and pinch for size" => {
            "При наведении пера двигайте пальцем для изменения непрозрачности и сведите пальцы для изменения размера"
        }
        "Whole" => "Полностью",
        "Width" => "Ширина",
        "Willow Charcoal" => "Ивовый уголь",
        "Winding fill" => "Заливка по правилу обхода",
        "With a mask selected, Paste puts the picture's brightness into the mask." => {
            "Если выбрана маска, команда «Вставить» переносит яркость изображения в маску."
        }
        "Worn Ink" => "Состаренные чернила",
        "X offset" => "Смещение по X",
        "X-Ray" => "Рентген",
        "Y offset" => "Смещение по Y",
        "Yellow" => "Жёлтый",
        "Zoom" => "Масштаб",
        "accessibility" => "Специальные возможности",
        "alpha lock" => "альфа-блокировка",
        "author photo" => "фото автора",
        "bicubic" => "бикубическая",
        "cancel" => "отмена",
        "clear signature" => "очистить подпись",
        "delete" => "удалить",
        "distance" => "расстояние",
        "distortion" => "искажение",
        "drag and drop export" => "Экспорт перетаскиванием",
        "duplicate" => "дублировать",
        "fill layer" => "заливочный слой",
        "import" => "импорт",
        "interpolation" => "интерполяция",
        "magnetic" => "магнитный режим",
        "magnetics" => "магнитное притяжение",
        "mask" => "маска",
        "momentum" => "инерция",
        "more" => "ещё",
        "nearest" => "ближ.",
        "preview" => "предпросмотр",
        "share" => "поделиться",
        "stack" => "стек",
        "translated strings" => "переведённых строк",
        "velocity" => "скорость",
        "{count} artworks" => "Работ: {count}",
        "{used} of {maximum}" => "{used} из {maximum}",
        "Русский — встроенный" => "Русский — встроенный",
        "‹ Packs" => "‹ Пакеты",
        "‹ Settings" => "‹ Настройки",
        "← Packs" => "← Пакеты",
        "□ + Pen" => "□ + перо",
        "□ + Touch" => "□ + касание",
        "Checking the translation catalogue…" => "Проверка каталога переводов…",
        "{0} translation update(s) available. Open Community translations to review them." => {
            "Доступно обновлений переводов: {0}. Откройте раздел «Переводы сообщества», чтобы просмотреть их."
        }
        "{0} new community translation(s) available." => "Доступно новых переводов сообщества: {0}.",
        "Could not check for updates. The last cached catalogue is still available." => {
            "Не удалось проверить обновления. Последний сохранённый каталог по-прежнему доступен."
        }
        "‹ Language packs" => "‹ Языковые пакеты",
        "Reviewed community translations. Packages are checked before installation." => {
            "Переводы сообщества проходят проверку перед публикацией. Каждый пакет проверяется перед установкой."
        }
        "Connecting to the community catalogue…" => "Подключение к каталогу сообщества…",
        "No translations are currently listed. Check back after new packs are reviewed." => {
            "Сейчас в каталоге нет переводов. Загляните позже, когда появятся новые проверенные пакеты."
        }
        "by {0}" => "от {0}",
        "Update available" => "Доступно обновление",
        "Installed version is up to date" => "Установлена последняя версия",
        "Local edits detected. Updates preserve them and keep a backup." => {
            "Обнаружены локальные изменения. При обновлении они сохранятся, а резервная копия останется доступной."
        }
        "Update installed translation?" => "Обновить установленный перевод?",
        "The app compares your installed pack with its previous Hub version. " => {
            "Приложение сравнит установленный пакет с его предыдущей версией в каталоге. "
        }
        "Your local changes are preserved, conflicting local values win, and a backup is created before changed content is saved." => {
            "Ваши локальные изменения сохранятся, при конфликтах приоритет останется за локальными значениями, а перед сохранением изменённых данных будет создана резервная копия."
        }
        "Update and merge" => "Обновить и объединить",
        "{0} · {1} translated strings" => "{0} · переведено строк: {1}",
        "{0} translated strings · Updated {1}" => "Переведено строк: {0} · обновлено {1}",
        "{} is installed and active." => "{} установлен и активен.",
        "Could not save the pack." => "Не удалось сохранить языковой пакет.",
        "Could not share pack." => "Не удалось поделиться языковым пакетом.",
        "Could not delete pack." => "Не удалось удалить языковой пакет.",
        "Could not create the pack." => "Не удалось создать языковой пакет.",
        "Refresh" => "Обновить",
        "The pair becomes two brushes again, side by side in the set. It can't be undone." => "Кисти снова станут двумя отдельными кистями в наборе. Это действие нельзя отменить.",
        "A locked layer can’t be deleted. Unlock it first." => "Заблокированный слой нельзя удалить. Сначала разблокируйте его.",
        "Resetting the brush will bring it back to how it is now. It can't be undone." => "Сброс сохранит текущее состояние кисти как исходное. Это действие нельзя отменить.",
        "It goes back to its last reset point, or to how it came. It can't be undone." => "Кисть вернётся к последней точке сброса или исходным настройкам. Это действие нельзя отменить.",
        "Its colours keep their values and look as the new profile shows them, in the time-lapse recording too." => "Значения цветов сохранятся, но их отображение изменится в соответствии с новым профилем. Это также отразится на записи таймлапса.",
        "An artwork opens zoomed and turned as it was left." => "Работа открывается с тем же масштабом и поворотом, с которыми вы её закрыли.",
        "A fitted canvas keeps clear of the top bar and the sidebar." => "Вписанный холст не заходит под верхнюю и боковую панели.",
        "Strokes made in an adjustment undo together once it is left." => "Все мазки, сделанные в режиме коррекции, отменяются одним действием после выхода из него.",
        "How far the pen moves before a brush's speed dynamics count it as fast." => "Какое расстояние должен пройти стилус, чтобы динамика скорости кисти считала движение быстрым.",
        "A floating bar of undo, redo, zoom, move and fit for one finger." => "Плавающая панель отмены, повтора, масштабирования и перемещения для управления одним пальцем.",
        "A message names the colour once it stops changing." => "Когда цвет перестаёт меняться, приложение показывает его название.",
        "Undo, redo, tools and panels click as they are used." => "При отмене, повторе и использовании инструментов и панелей воспроизводятся звуки.",
        "A tap lands where the finger first touched, even if it drifts before lifting." => "Касание регистрируется в исходной точке, даже если палец немного сместился перед отрывом.",
        "Nothing imported yet. Import a .procraft-plugin file to add one." => "Пока ничего не импортировано. Импортируйте файл .procraft-plugin, чтобы добавить плагин.",
        "This sound couldn't be used. On the computer, pick a WAV file." => "Не удалось использовать этот звук. Выберите WAV-файл на компьютере.",
        "Brushes will be added to the library when a canvas opens." => "Кисти будут добавлены в библиотеку при открытии холста.",
        "The brush library couldn't be kept. The disk may be full: brushes brought in or changed since are lost when ProCraft closes, unless some room is made." => "Не удалось сохранить библиотеку кистей. Возможно, на диске закончилось место: добавленные или изменённые кисти будут потеряны после закрытия ProCraft, если не освободить место.",
        _ => source,
    };
    if translated == source { translate_dynamic(source) } else { Cow::Borrowed(translated) }
}

/// Short labels for the six narrow tabs in the Actions panel.
/// These are deliberately shorter than the full translations so they fit without touching.
pub fn tab_label<'a>(source: &'a str) -> Cow<'a, str> {
    if let Some(translated) = crate::language_packs::translate_override(source) {
        return translated;
    }
    match source {
        "Add" => Cow::Borrowed("Добавить"),
        "Canvas" => Cow::Borrowed("Холст"),
        "Share" => Cow::Borrowed("Экспорт"),
        "Video" => Cow::Borrowed("Видео"),
        "Prefs" => Cow::Borrowed("Настр."),
        "Help" => Cow::Borrowed("Справка"),
        _ => translate(source),
    }
}

fn translate_dynamic<'a>(source: &'a str) -> Cow<'a, str> {
    if let Some(rest) = source.strip_prefix("Share ") {
        return Cow::Owned(format!("Поделиться {}", translate(rest).as_ref()));
    }
    if let Some(rest) = source.strip_prefix("Version ") {
        return Cow::Owned(format!("Версия {rest}"));
    }
    if let Some(rest) = source.strip_prefix("Made by ") {
        return Cow::Owned(format!("Автор: {rest}"));
    }
    if let Some(rest) = source.strip_prefix("Last reset point: ") {
        return Cow::Owned(format!("Последняя точка сброса: {rest}"));
    }
    if let Some(rest) = source.strip_prefix("Frame ")
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("Кадр {rest}"));
    }
    if let Some(rest) = source.strip_prefix("Layer ")
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("Слой {rest}"));
    }
    if let Some(rest) = source.strip_prefix("Delete ")
        && let Some(number) = rest.strip_suffix(" artworks?").or_else(|| rest.strip_suffix(" artwork?"))
        && number.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("Удалить {} {}?", number, artwork_word(number, true)));
    }
    if let Some((used, maximum)) = source.split_once(" of ")
        && !used.is_empty()
        && !maximum.is_empty()
        && used.chars().all(|c| c.is_ascii_digit())
        && maximum.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("{used} из {maximum}"));
    }
    if let Some(number) = source.strip_suffix(" artworks").or_else(|| source.strip_suffix(" artwork"))
        && number.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("{number} {}", artwork_word(number, false)));
    }
    if source.starts_with("Selection Threshold ") {
        return Cow::Owned(format!("Порог выделения {}", source.trim_start_matches("Selection Threshold ")));
    }
    if let Some(count) =
        source.strip_prefix("This canvas holds at most ").and_then(|rest| rest.strip_suffix(" layers."))
        && count.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("На этом холсте можно создать не более {count} слоёв."));
    }
    if let Some(name) = source.strip_prefix("Delete “").and_then(|rest| rest.strip_suffix("”?")) {
        return Cow::Owned(format!("Удалить «{name}»?"));
    }
    if let Some(number) = source.strip_prefix("Selection ")
        && !number.is_empty()
        && number.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("Выделение {number}"));
    }
    if source.starts_with("Threshold ") {
        return Cow::Owned(format!("Порог {}", source.trim_start_matches("Threshold ")));
    }
    if let Some(rest) = source.strip_prefix("QuickMenu ")
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return Cow::Owned(format!("Быстрое меню {rest}"));
    }
    Cow::Borrowed(source)
}

fn artwork_word(number: &str, accusative: bool) -> &'static str {
    let n = number.parse::<u64>().unwrap_or(0);
    let last_two = n % 100;
    let last = n % 10;
    if (11..=14).contains(&last_two) {
        "работ"
    } else if last == 1 {
        if accusative { "работу" } else { "работа" }
    } else if (2..=4).contains(&last) {
        "работы"
    } else {
        "работ"
    }
}

#[cfg(test)]
mod tests {
    use super::translate;

    #[test]
    fn canvas_information_is_translated() {
        assert_eq!(translate("Maximum layers"), "Максимальное количество слоёв");
        assert_eq!(translate("Pixel width"), "Ширина в пикселях");
        assert_eq!(translate("6 of 230"), "6 из 230");
    }

    #[test]
    fn desktop_navigation_and_tool_labels_are_translated() {
        for (source, expected) in [
            ("Actions", "Действия"),
            ("Adjustments", "Коррекция"),
            ("Video", "Видео"),
            ("Prefs", "Настройки"),
            ("Help", "Справка"),
            ("Cut", "Вырезать"),
            ("Copy", "Копировать"),
            ("Disc", "Диск"),
            ("Classic", "Классика"),
            ("Harmony", "Гармония"),
            ("Complementary", "Дополнительная"),
            ("Photo", "Фото"),
            ("Select", "Выбрать"),
        ] {
            assert_eq!(translate(source), expected, "{source}");
        }
        assert_eq!(translate("Tap + to start a new canvas"), "Нажмите «+», чтобы создать холст");
        assert_eq!(translate("Made by "), "Автор: ");
        for (source, expected) in [
            ("Snapping", "Привязка"),
            ("Width", "Ширина"),
            ("Millimeters", "Миллиметры"),
            ("Centimeters", "Сантиметры"),
            ("Inches", "Дюймы"),
            ("Pixels", "Пиксели"),
            ("Backspace", "Удалить"),
            ("Next", "Далее"),
            ("Lossless", "Без потерь"),
            ("Automatic", "Авто"),
            ("Freehand", "От руки"),
            ("Rectangle", "Прямоуг."),
            ("Ellipse", "Эллипс"),
            ("Invert", "Инверт."),
            ("Feather", "Растуш."),
            ("Save & Load", "Сохр."),
            ("Color Fill", "Залив."),
            ("Flip Horizontal", "Гориз."),
            ("Flip Vertical", "Вертик."),
        ] {
            assert_eq!(translate(source), expected, "{source}");
        }
    }

    #[test]
    fn narrow_actions_tabs_use_compact_russian_labels() {
        assert_eq!(super::tab_label("Share"), "Экспорт");
        assert_eq!(super::tab_label("Prefs"), "Настр.");
        assert_eq!(super::tab_label("Help"), "Справка");
    }

    #[test]
    fn desktop_tool_headers_and_studio_controls_are_translated() {
        for (source, expected) in [
            ("Drawing Pad", "Поле рисования"),
            ("Randomise", "Случайно"),
            ("Exporting", "Экспорт"),
            ("Max Resolution", "Максимальное разрешение"),
            ("Web Ready", "Для веба"),
            ("Twirl Right", "Завихрение вправо"),
            ("Twirl Left", "Завихрение влево"),
            ("Reconstruct", "Восстановить"),
        ] {
            assert_eq!(translate(source), expected, "{source}");
        }
    }

    #[test]
    fn remaining_controls_and_gallery_actions_are_translated() {
        for (source, expected) in [
            ("cancel", "отмена"),
            ("import", "импорт"),
            ("Mask", "Маска"),
            ("mask", "маска"),
            ("Fill Layer", "Заливочный слой"),
            ("Alpha Lock", "Альфа-блокировка"),
            ("Alpha Lock on", "Включена альфа-блокировка"),
            ("Alpha Lock off", "Отключена альфа-блокировка"),
            ("Bicubic", "Бикубическая"),
            ("Interpolation", "Интерполяция"),
            ("Magnetics", "Магнитное притяжение"),
            ("Magnetic", "Магнитный режим"),
            ("Distance", "Расстояние"),
            ("Velocity", "Скорость"),
            ("Momentum", "Инерция"),
            ("Distortion", "Искажение"),
            ("Stack", "Стопка"),
            ("Preview", "Предпросмотр"),
            ("Share", "Поделиться"),
            ("Duplicate", "Дублировать"),
            ("Delete", "Удалить"),
            ("More", "Ещё"),
        ] {
            assert_eq!(translate(source), expected, "{source}");
        }
        assert_eq!(translate("More Options"), "Дополнительные параметры");
    }

    #[test]
    fn requested_ui_labels_are_translated() {
        for (source, expected) in [
            ("Licenses", "Лицензии"),
            ("Language packs", "Языковые пакеты"),
            ("Maximum Speed Distance", "Порог скорости кисти"),
            ("Soft Airbrush", "Мягкий аэрограф"),
            ("Pencils", "Карандаши"),
            ("Cancel", "Отмена"),
            ("Import", "Импортировать"),
            ("Basics", "Основные"),
            ("Ok", "ОК"),
            ("OK", "ОК"),
            ("Combine down", "Объединить с нижним слоем"),
            ("Combine Down", "Объединить с нижним слоем"),
            ("Merge down", "Объединить с нижним слоем"),
            ("Merge Down", "Объединить с нижним слоем"),
            ("Clipping mask", "Обтравочная маска"),
            ("Clipping Mask", "Обтравочная маска"),
            ("Gamma", "Гамма"),
            ("Red", "Красный"),
            ("Green", "Зелёный"),
            ("Blue", "Синий"),
            ("Cyan", "Голубой"),
            ("Magenta", "Пурпурный"),
            ("Yellow", "Жёлтый"),
            ("Shadows", "Тени"),
            ("Midtones", "Средние тона"),
            ("Highlights", "Света"),
        ] {
            assert_eq!(translate(source), expected, "{source}");
        }
    }

    #[test]
    fn unknown_text_falls_back_to_english() {
        assert_eq!(translate("A future upstream label"), "A future upstream label");
    }
}
