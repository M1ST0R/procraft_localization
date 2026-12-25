//! Russian strings for the desktop (egui) build.
//!
//! Kept at the renderer boundary so labels from the desktop UI and shared core use the same
//! vocabulary. Unknown strings deliberately fall back to their English source.

use std::borrow::Cow;

pub fn translate<'a>(source: &'a str) -> Cow<'a, str> {
    translate_for_language(source, procraft_core::app_language())
}

fn translate_for_language<'a>(source: &'a str, app_language: &str) -> Cow<'a, str> {
    if let Some(translated) = crate::language_packs::translate_override(source) {
        return translated;
    }
    // The fork's refined Russian overlay must not replace another language selected in the app.
    if app_language != "ru" {
        return Cow::Borrowed(procraft_core::tr(source));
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
        _ => source,
        "\n\nEach graphics backend has been tried. Updating the graphics driver may help." => {
            "\n\nПерепробованы все графические системы. Попробуйте обновить графический драйвер."
        }
        "\n\nIt was the tablet's driver. ProCraft now starts without the driver's WinTab until it is updated: the pen's pressure comes through Windows Ink, if the tablet's settings have it on." => {
            "\n\nЭто был драйвер планшета. ProCraft теперь запускается без драйвера WinTab до тех пор, пока он не будет обновлен: давление ручки поступает через Windows Ink, если в настройках планшета это включено."
        }
        "\n\nStart it again to try another graphics backend." => {
            "\n\nПерезапустите ProCraft, чтобы попробовать другую графическую систему."
        }
        "“{0}” can't be changed while a layer in it is hidden." => {
            "Нельзя изменить \"{0}\", пока один из слоёв внутри скрыт."
        }
        "“{0}” can't be changed while another layer is shown alone." => {
            "Нельзя изменить \"{0}\", пока другой слой открыт в режиме соло."
        }
        "“{0}” can't be changed while it is hidden." => "Нельзя изменить \"{0}\", пока этот элемент скрыт.",
        "“{0}” can't be changed while it is locked." => "Нельзя изменить \"{0}\", пока этот элемент заблокирован.",
        "“{0}” can't be changed while its group is hidden." => "Нельзя изменить \"{0}\", пока его группа скрыта.",
        "“{0}” can't be changed while its layer is hidden." => "Нельзя изменить \"{0}\", пока его слой скрыт.",
        "“{0}” can't be liquified while its alpha is locked." => {
            "Нельзя применить пластику к \"{0}\", пока альфа-канал заблокирован."
        }
        "“{0}” can't be painted while it is hidden." => "Нельзя рисовать на \"{0}\", пока слой скрыт.",
        "“{0}” can't be painted while it is locked." => "Нельзя рисовать на \"{0}\", пока слой заблокирован.",
        "“{0}” couldn't be put where you can get it back, so it was kept. Deleting it for good can't be undone." => {
            "Не удалось переместить «{0}» туда, откуда это можно вернуть, поэтому ничего не удалено. Удаление навсегда нельзя отменить."
        }
        "“{0}” goes, and its settings with it." => "\"{0}\" будет удалён вместе с настройками.",
        "“{0}” holds no layers to change." => "В \"{0}\" нет слоёв для изменения.",
        "“{0}” is a group: choose one of its layers to paint on." => {
            "\"{0}\" - группа. Выберите внутри неё слой для рисования."
        }
        "“{0}” is a group: choose one of the layers in it." => "\"{0}\" - группа. Выберите один из её слоёв.",
        "“{0}” is on every mesh of this texture set." => {
            "\"{0}\" используется на всех сетках этого набора текстур."
        }
        "{0} (Inverted)" => "{0} (инвертировано)",
        "{0} {1}" => "{0} {1}",
        "{0} {1} was turned off: {2}" => "{0} {1} отключён: {2}",
        "{0} {1}, {2} at {3} {4}" => "{1} {0} {2} г., {3} {4}",
        "{0} × {1}{2}" => "{0} × {1}{2}",
        "{0} × {1}px" => "{0} × {1} пкс",
        "{0} and {1}" => "{0} и {1}",
        "{0} and {1} now come as plugins. Your settings are kept: import each plugin and it picks them up." => {
            "{0} и {1} теперь доступны как плагины. Импортируйте каждый плагин, чтобы он подхватил сохранённые настройки."
        }
        "{0} artworks" => "Работ: {0}",
        "{0} asks to use the internet. To let it, turn on Network on its card in Plugins." => {
            "{0} просит использовать интернет. Чтобы разрешить это, включите Сеть на своей карте в Плагины."
        }
        "{0} brushes imported, {1} drawn by the built-in reader." => {
            "Импортировано кистей: {0}. Из них встроенным модулем отрисовано: {1}."
        }
        "{0} brushes imported." => "Импортировано кистей: {0}.",
        "{0} bytes for {1} × {2} pixels" => "{0} байт для {1} × {2} пикселей",
        "{0} couldn't be begun" => "Не удалось начать: {0}",
        "{0} couldn't be kept" => "Не удалось сохранить: {0}",
        "{0} couldn't be put in place" => "Не удалось разместить: {0}",
        "{0} couldn't be read" => "Не удалось прочитать: {0}",
        "{0} couldn't be renamed" => "Не удалось переименовать: {0}",
        "{0} couldn't be replaced" => "Не удалось заменить: {0}",
        "{0} couldn't be written" => "Не удалось записать: {0}",
        "{0} couldn't read this file" => "{0}: не удалось прочитать файл",
        "{0} couldn't read this file." => "{0}: не удалось прочитать файл.",
        "{0} couldn't read this pack" => "{0}: не удалось прочитать пакет",
        "{0} couldn't read this pack." => "{0}: не удалось прочитать пакет.",
        "{0} days ago" => "{0} дней назад",
        "{0} downloads" => "Загрузок: {0}",
        "{0} Dual" => "{0} (второй наконечник кисти)",
        "{0} files couldn't be imported." => "Не удалось импортировать {0} файлов.",
        "{0} frames of the time-lapse can't be read on this computer: the one before each shows in its place." => {
            "Не удалось прочитать кадры таймлапса на этом компьютере ({0}). Вместо каждого показан предыдущий кадр."
        }
        "{0} frames of the time-lapse can't be read on this device: the one before each shows in its place." => {
            "Не удалось прочитать кадры таймлапса на этом устройстве ({0}). Вместо каждого показан предыдущий кадр."
        }
        "{0} frames recorded. Made: {1}, {2} s, {3} x {4}, {5} bytes. " => {
            "Записано кадров: {0}. Создано: {1}, {2} с, {3} × {4}, {5} байт. "
        }
        "{0} frames.\n" => "Кадров: {0}.\n",
        "{0} hours ago" => "Часов назад: {0}",
        "{0} is there already" => "Уже существует: {0}",
        "{0} isn't a file's name" => "\"{0}\" не является именем файла",
        "{0} isn't a folder" => "\"{0}\" не является папкой",
        "{0} isn't there" => "Не найдено: {0}",
        "{0} items couldn't be put where you can get them back, so they were kept. Deleting them for good can't be undone." => {
            "Не удалось переместить объекты ({0}) туда, откуда их можно вернуть, поэтому они сохранены. Удаление навсегда нельзя отменить."
        }
        "{0} Its brushes came in with the built-in reader instead, so they may look a little different. {1} is still on." => {
            "{0} Кисти загружены встроенным модулем и могут выглядеть иначе. {1} по-прежнему включён."
        }
        "{0} MB" => "{0} МБ",
        "{0} minutes ago" => "Минут назад: {0}",
        "{0} months ago" => "{0} мес. назад",
        "{0} now comes as a plugin. Your setting is kept: import the plugin and it picks it up." => {
            "{0} теперь доступен как плагин. Импортируйте его, чтобы он подхватил сохранённую настройку."
        }
        "{0} of {1} artworks couldn't be exported and were left out." => {
            "Экспортировано не всё: не удалось сохранить работы ({0} из {1})."
        }
        "{0} of {1} from the gallery" => "{0} из {1} в галерее",
        "{0} plugins have an update." => "Плагинов с обновлениями: {0}.",
        "{0} plugins updated." => "Обновлено плагинов: {0}.",
        "{0} saved to Gallery" => "Сохранено в галерее: {0}",
        "{0} seconds ago" => "Секунд назад: {0}",
        "{0} stopped. {1}" => "Работа {0} остановлена. {1}",
        "{0} stopped. {1} Turn it on again in Actions › Plugins." => {
            "{0} остановлен. {1} Включите его снова в разделе Действия › Плагины."
        }
        "{0} to {1}" => "от {0} до {1}",
        "{0} took too long" => "{0}: превышено время выполнения",
        "{0} took too long with this file." => "{0}: превышено время обработки файла.",
        "{0} took too long with this pack." => "{0}: превышено время обработки пакета.",
        "{0} updates" => "Обновлений: {0}",
        "{0} wasn't found once renamed" => "Не найдено после переименования: {0}",
        "{0} wasn't updated: {1}" => "{0} не обновлён: {1}",
        "{0} wasn't written" => "Не записано: {0}",
        "{0} years ago" => "Лет назад: {0}",
        "{0}, folded" => "{0}, свёрнуто",
        "{0}: {1}" => "{0}: {1}",
        "{0}: There's no GPU device to draw it with." => "{0}: нет графического устройства для отрисовки.",
        "{0}: this file couldn't be read." => "{0}: не удалось прочитать файл.",
        "{0}: this isn't a font that can be used." => "{0}: этот шрифт не поддерживается.",
        "{0}{1} — ProCraft" => "{0}{1} - ProCraft",
        "{0}″ × {1}″" => "{0}″ × {1}″",
        "{0}°" => "{0}°",
        "{0}h {1}m" => "{0} ч {1} мин",
        "{0}pt" => "{0} пт",
        "{0}px" => "{0} пкс",
        "{0}s" => "{0} с",
        "{name} copy" => "{name} (копия)",
        "1 brush imported, {0} drawn by the built-in reader." => {
            "Импортирована 1 кисть. Из них встроенным модулем отрисовано: {0}."
        }
        "1 brush imported." => "Импортирована 1 кисть.",
        "1 download" => "1 загрузка",
        "1 of {0} artworks couldn't be exported and was left out." => {
            "Экспортировано не всё: не удалось сохранить 1 работу из {0}."
        }
        "1 plugin has an update." => "Есть обновление для 1 плагина.",
        "1 plugin updated." => "Обновлён 1 плагин.",
        "1 update" => "1 обновление",
        "2B Compressed" => "2B Сжатый уголь",
        "30 Seconds" => "30 секунд",
        "3D" => "3D",
        "4 × 6 Photo" => "Фото 4 × 6",
        "4B Compressed" => "4B Сжатый уголь",
        "6B Compressed" => "6B Сжатый уголь",
        "A brush file couldn't be read." => "Не удалось прочитать файл кисти.",
        "A brush that comes with the app can't be combined. Duplicate it first." => {
            "Кисть, которая поставляется с приложением, не может быть объединена. Сначала дублируйте ее."
        }
        "A colour triangle in Classic, colour labels on layers and ColorDrop tools, each with a switch of its own." => {
            "Цветовой треугольник в режиме «Классика», цветовые метки слоёв и инструменты ColorDrop — каждая функция включается отдельно."
        }
        "A combined brush can't take another one. Uncombine it first." => {
            "К паре кистей нельзя добавить третью. Сначала разделите пару."
        }
        "a day ago" => "день назад",
        "a few seconds ago" => "несколько секунд назад",
        "A file couldn't be imported." => "Не удалось импортировать файл.",
        "A GitHub repository (owner/name or its address), or the https address of a plugin file." => {
            "Репозиторий GitHub (owner/name или его адрес) или https-адрес файла плагина."
        }
        "a minute ago" => "минуту назад",
        "A model can have four lights at most." => "Для модели доступно не больше четырёх источников света.",
        "a moment ago" => "только что",
        "a month ago" => "месяц назад",
        "A new library couldn't be made." => "Не удалось создать библиотеку.",
        "A newer version of this plugin is already imported." => "Уже импортирована более новая версия этого плагина.",
        "A picked layer's opacity changed sets every picked layer's." => {
            "Изменение прозрачности выбранного слоя устанавливает прозрачность всех выбранных слоев."
        }
        "A plugin already here takes this one's place." => "Вместо этого используется уже установленный плагин.",
        "A plugin stopped. {0}" => "Плагин остановлен. {0}",
        "a plugin's {0}" => "плагин: {0}",
        "A plugin's folder can't be reached. Pick the folder again on the plugin's card to keep using it." => {
            "Папка плагина недоступна. Выберите её заново в карточке плагина, чтобы продолжить работу."
        }
        "A quick pinch leaves the canvas's size as it is, rather than fitting it." => {
            "Быстрое прижатие оставляет размер холста таким, как он есть, а не изменяет его."
        }
        "A ring of your recent colours and brushes that opens where the pen is: set a pen button to Pop-up palette in Prefs, Pen buttons, then tap a colour or a brush to take it." => {
            "Кольцо последних цветов и кистей открывается рядом с пером. Назначьте кнопку пера на «Всплывающую палитру» в разделе «Кнопки пера», затем коснитесь цвета или кисти, чтобы выбрать их."
        }
        "A touch on the canvas with a panel open paints at once and leaves the panel up." => {
            "Прикосновение к холсту с панелью открывает краски сразу и оставляет панели вверх."
        }
        "A two-finger gesture leaves the canvas's turn as it is." => {
            "Жест двумя пальцами оставляет поворот холста таким, как он есть."
        }
        "A video can't be placed on a model." => "Видео нельзя поместить на модель.",
        "a year ago" => "год назад",
        "Aberdeen" => "Aberdeen",
        "Abergele" => "Абергеле",
        "Acetate" => "Ацетат",
        "Add (blend mode)" => "Сложение",
        "Add a Layer" => "Добавить слой",
        "Add a picture" => "Добавить изображение",
        "Add palette" => "Добавить палитру",
        "add picture" => "добавить картинку",
        "Adjustment" => "Коррекция",
        "Adjustment applied" => "Коррекция применена",
        "Advanced mesh off" => "Расширенная сетка выключена",
        "Advanced mesh on" => "Расширенная сетка включена",
        "Ainslie" => "Ainslie",
        "Align Center" => "Выравнивание по центру",
        "Align Left" => "Выровнять влево",
        "Align Right" => "Выровнять справа",
        "Allambee" => "Allambee",
        "Alpha" => "Альфа-канал",
        "Alpha Lock is on" => "Альфа-канал заблокирован",
        "Alpha threshold" => "Порог альфа-канала",
        "Alt" => "Alt",
        "AM" => "ДП",
        "Amber Cove" => "Янтарная бухта",
        "an hour ago" => "час назад",
        "An in-between goes between two frames of one layer each, with something drawn." => {
            "Промежуточный кадр можно вставить между двумя кадрами, если в каждом есть один непустой слой."
        }
        "Andromeda" => "Андромеда",
        "animated {0}" => "анимация {0}",
        "Animated rotate" => "Анимация вращения",
        "Animated swing" => "Анимация качания",
        "Animation" => "Анимация",
        "Animation duration" => "Длительность анимации",
        "Another import or an export is still under way. Try again once it has finished." => {
            "Импорт или экспорт уже выполняется. Дождитесь его завершения и повторите попытку."
        }
        "Another plugin already holds a setting this one needs." => {
            "Нужный этому плагину параметр уже занят другим плагином."
        }
        "Another reference window" => "Новое окно референса",
        "Anwen Pencil" => "Карандаш Энвен",
        "Apple Pencil" => "Apple Pencil",
        "Apple Pencil double-tap" => "Двойное касание Apple Pencil",
        "Apple Pencil squeeze" => "Сжатие Apple Pencil",
        "Apply Brush" => "Применить кисть",
        "April" => "апреля",
        "Aqueduct" => "Аквадук",
        "Arame" => "Arame",
        "Arc" => "Дуга",
        "Arcadia" => "Аркадия",
        "Arctic Golden" => "Арктическое золото",
        "Are you sure you want to delete these artworks?\nThis cannot be undone." => {
            "Удалить эти произведения?\nЭто действие нельзя отменить."
        }
        "Artist Crayon" => "Художественный восковой мелок",
        "Artworks" => "Работы",
        "Artworks and models" => "Работы и модели",
        "Aspect Lock" => "Сохранять пропорции",
        "Assisted" => "С привязкой",
        "Attributes" => "Свойства",
        "Auditorium" => "Зал",
        "August" => "августа",
        "Augustine" => "Augustine",
        "Austen" => "Austen",
        "Auto-hide Interface" => "Интерфейс автоматического скрытия",
        "Automatic ({0})" => "Авто ({0})",
        "Automatic Selection" => "Автовыделение",
        "Backcountry" => "Дикая местность",
        "Bamboo" => "Бамбук",
        "Banksia" => "Banksia",
        "bar corner" => "угол панели",
        "Beach" => "Пляж",
        "Bedford" => "Bedford",
        "Bee-eater" => "Сипуха",
        "Behind" => "Позади",
        "Belmont" => "Belmont",
        "Beluga" => "Белуха",
        "Belvedere" => "Belvedere",
        "Ben Day" => "Точки Бен-Дэя",
        "Best" => "Наилучшее",
        "Better" => "Повышенное",
        "Bigger by 1%" => "Увеличить на 1%",
        "Bigger by 10%" => "Увеличить на 10%",
        "Bigger by 5%" => "Увеличить на 5%",
        "Bilby" => "Билби",
        "Bittern" => "Выпь",
        "Black" => "Чёрный",
        "Blackwater" => "Блэквотер",
        "Bladegrass" => "Лезвинка",
        "Blank" => "Пусто",
        "blend mode" => "режим наложения",
        "blend modes" => "режимы смешивания",
        "Blend primary frame" => "Смешать с текущим кадром",
        "Bloodstone" => "Кровавый камень",
        "Blotch" => "Пятно крупное",
        "Blotchy" => "Пятнистый",
        "Bluebird" => "Синяя птица",
        "Bluestar" => "Голубая звезда",
        "blur" => "размытие",
        "Bokeh Lights" => "Огни боке",
        "Bolt" => "Болт",
        "Border overlap" => "Перекрытие краёв",
        "Boscastle" => "Boscastle",
        "Bottlebrush" => "Кисть-щетка",
        "Bougainville" => "Бугенвиллея",
        "Bounty" => "Дар",
        "Brandt Ink" => "Чернила Brandt",
        "Brickwork" => "Кирпичная кладка",
        "Bridgeport" => "Bridgeport",
        "Bright Eyed" => "Яркий взгляд",
        "Broad Pen" => "Широкое перо",
        "Brookbank" => "Brookbank",
        "Browse community translations" => "Переводы сообщества",
        "Browse plugins" => "Обзор плагинов",
        "Brush extras" => "Дополнения для кистей",
        "Brush Libraries" => "Библиотеки кистей",
        "brush library" => "библиотека кистей",
        "Brush Library" => "библиотека кистей",
        "Brush Pressure Slider" => "Ползунок нажима кисти",
        "brush set" => "набор кистей",
        "Brush Set" => "Набор кистей",
        "Brush size" => "Размер кисти",
        "Brush Size Slider" => "Ползунок размера кисти",
        "Brush size: {0}" => "Размер кисти: {0}",
        "Brush size: drag" => "Размер кисти: перетаскивание",
        "Brushes added to the library." => "Кисти добавлены в библиотеку.",
        "Brushtail" => "Хвосток",
        "Bubbles" => "Пузыри",
        "Burnished Gold" => "Полированное золото",
        "Burnt Tree" => "Гашеное дерево",
        "Burst" => "Всплеск",
        "Butcherbird" => "Мясник",
        "By {0}" => "Автор: {0}",
        "By 10%" => "На 10%",
        "By 5%" => "На 5%",
        "Caged" => "В клетке",
        "Can't drag it out" => "Не удалось перетащить",
        "Can't export" => "Не удалось экспортировать",
        "Can't import" => "Не удалось импортировать",
        "Can't import it" => "Не удалось импортировать",
        "Can't import this file" => "Не удалось импортировать файл",
        "Can't import this plugin" => "Не удалось импортировать плагин",
        "Can't insert it" => "Не удалось вставить",
        "Can't install this plugin" => "Не удаётся установить этот плагин",
        "Can't keep the artwork" => "Не удалось сохранить работу",
        "Can't keep the time-lapse" => "Не удалось сохранить таймлапс",
        "Can't open the artwork" => "Не удалось открыть работу",
        "Can't open the file" => "Не удалось открыть файл",
        "Can't open the model" => "Не удалось открыть модель",
        "Can't open the picture" => "Не удалось открыть изображение",
        "Can't paste" => "Не удалось вставить",
        "Can't run: its files don't hold up." => "Не удалось запустить: файлы повреждены.",
        "Can't save" => "Не удалось сохранить",
        "Canvas copied" => "Холст скопирован",
        "Caramel" => "Карамель",
        "Carbon Stick" => "Угольный стержень",
        "Caslon" => "Caslon",
        "Casuarina" => "Casuarina",
        "Cell Wall" => "Сетка соты",
        "Cement" => "Цемент",
        "change background color" => "изменить цвет фона",
        "change pictures" => "изменить картинки",
        "Charcoal Roll" => "Угольный рулон",
        "Charming" => "Очаровательный",
        "Check for updates" => "Проверить обновления",
        "Checker Fill" => "Шахматная заливка",
        "Checkerboard" => "Шахматная доска",
        "checking a layer" => "проверка слоя",
        "Checking…" => "Проверка…",
        "Chisel Nib" => "Резец",
        "Choose" => "Выбрать",
        "Choose a Folder" => "Выберите папку",
        "Choose a Folder for {0}" => "Выберите папку для {0}",
        "Choose PDF quality" => "Выберите качество PDF",
        "chosen layers as PNGs" => "выбранные слои в PNG",
        "Chroma" => "Хрома",
        "Cinnamon" => "Корица",
        "Circle" => "Круг",
        "City" => "Город",
        "Clay" => "Глина",
        "clear layer" => "очистить слой",
        "clear selection" => "снять выделение",
        "Clear swatch" => "Очистить образец",
        "Clear the layer" => "Очистить слой",
        "Close group" => "Закрытая группа",
        "close selection" => "закрыть выбор",
        "Close what is open, or set the canvas upright" => "Закрыть открытое окно или выровнять холст",
        "Cloudforest" => "Облачный лес",
        "CMYK" => "CMYK",
        "Coast" => "Побережье",
        "Cobalt" => "Кобальт",
        "Cockatiel" => "Кокалики",
        "Cockle" => "Коккулес",
        "Collapse" => "Свернуть",
        "Collapse All" => "Свернуть всё",
        "Collapsed" => "Свёрнуто",
        "color patterns" => "цветовые модели",
        "Color profiles" => "Цветовые профили",
        "ColorDrop measures what it fills on every layer seen." => {
            "ColorDrop измеряет, что оно заполняет на каждом видном слое."
        }
        "Colour tools" => "Инструменты цвета",
        "Colours" => "Цвета",
        "combine down" => "сгруппировать с нижним",
        "Comic" => "Комикс",
        "Community" => "Сообщество",
        "Community plugins" => "Плагины сообщества",
        "Concrete Block" => "Бетонный блок",
        "Confetti" => "Конфетти",
        "Copied to paste here: the system clipboard didn't take the picture." => {
            "Изображение скопировано для вставки в ProCraft. Системный буфер обмена его не принял."
        }
        "Copperwing" => "Медное крыло",
        "Copy link" => "Скопировать ссылку",
        "Copy the canvas" => "Копировать холст",
        "Copy the layer" => "Копировать слой",
        "copying" => "копирование",
        "Coral" => "Коралл",
        "Core plugins" => "Встроенные плагины",
        "Coromandel" => "Coromandel",
        "Correa" => "Correa",
        "Corrugated Iron" => "Гофрированное железо",
        "Cotton" => "Хлопок",
        "Cottonbud" => "Ватная палочка",
        "Cottonmouth" => "Гюрза",
        "Couldn't be deleted" => "Не удалось удалить",
        "couldn't be exported" => "не удалось экспортировать",
        "couldn't be kept" => "не могла быть сохранена",
        "couldn't be shared" => "нельзя поделиться",
        "Couldn't check for updates." => "Не удалось проверить обновления.",
        "Couldn't connect. Check your internet connection." => {
            "Не удалось подключиться. Проверьте подключение к интернету."
        }
        "Couldn't import the file" => "Не удалось импортировать файл",
        "Couldn't reach the plugin list." => "Не удалось получить список плагинов.",
        "Couldn't reach the plugin list. This is the list from {0}." => {
            "Не удалось получить список плагинов. Это список от {0}."
        }
        "Couldn't reach the plugin list. This is the list kept from before." => {
            "Не удалось получить список плагинов. Это ранее сохранённый список."
        }
        "Couldn't save to Gallery" => "Не удалось сохранить в галерею",
        "Couldn't save to Gallery without storage access" => "Для сохранения в галерею нужен доступ к хранилищу",
        "Cowslip" => "Подснежник",
        "Crane Lake" => "Красноозерное",
        "Create New Canvas Preset" => "Создать новую настройку холста",
        "Create palette from camera" => "Создание палитры из камеры",
        "Crooked Lane" => "Кривая аллея",
        "crop picture" => "кадрировать картинку",
        "Cropped" => "Холст обрезан",
        "Crosshatch" => "Перекрестная штриховка",
        "Crossley" => "Crossley",
        "Ctrl" => "Ctrl",
        "Ctrl+" => "Ctrl+",
        "Cubes" => "Кубы",
        "Curve" => "Кривая",
        "Cut the layer" => "Вырезать слой",
        "Cypress" => "Кипарис",
        "Daintree" => "Daintree",
        "Dalmore" => "Dalmore",
        "Daphne" => "Daphne",
        "Dark {name}" => "Тёмный оттенок {name}",
        "Dark Gray" => "Тёмно-серый",
        "Daydreamer" => "Мечтатель",
        "Daytime" => "Дневной свет",
        "De Soto" => "De Soto",
        "Debris Fill" => "Заливка мусором",
        "December" => "декабря",
        "Decimals" => "Десятичные",
        "Delays & Timers" => "Задержки и таймеры",
        "Delete “{0}”?" => "Удалить \"{0}\"?",
        "Delete {0} artworks?" => "Удалить выбранные работы ({0})?",
        "Delete {0} items?" => "Удалить выбранные элементы ({0})?",
        "Delete {0} stacks?" => "Удалить выбранные стопки ({0})?",
        "Delete for good?" => "Удалить навсегда?",
        "delete layer" => "удалить слой",
        "delete layers" => "удалить слои",
        "Delete Palette" => "Удалить палитру",
        "Delete picture" => "Удалить изображение",
        "delete pictures" => "удалить картинки",
        "delete selection" => "удалить выборку",
        "Delete these artworks?" => "Удалить эти произведения?",
        "Delete this artwork?" => "Удалить это произведение?",
        "Delete this group?" => "Удалить группу?",
        "Delete this picture?" => "Удалить это изображение?",
        "Deleted artworks go to the Recycle Bin, where you can get them back." => {
            "Удаленные произведения искусства идут в корзину, где вы можете получить их обратно."
        }
        "Deleted artworks go to the trash, where you can get them back." => {
            "Удалённые произведения искусства идут в корзину, где вы можете получить их обратно."
        }
        "Deleted artworks go to the Trash, where you can get them back." => {
            "Удалённые работы попадают в корзину, где вы можете получить их обратно."
        }
        "Deleting" => "Удаление",
        "Deselect" => "Снять выделение",
        "Deselect All" => "Снять выбор",
        "deselect material layer" => "снять выделение слоя материала",
        "Diagonal" => "Диагональ",
        "Diamonds" => "Бриллианты",
        "Disco" => "Диско",
        "Display" => "Экран",
        "Display P3 canvases show their brightest colors. Turn off if the bars blur or colors look dull on this screen." => {
            "Холсты Display P3 поддерживают расширенный цветовой охват. Отключите эту функцию, если панели размываются или цвета на экране выглядят тускло."
        }
        "distort transform" => "исказить",
        "Dithering" => "Дизеринг",
        "Do you want to delete this palette? You can't undo this." => {
            "Хотите ли вы удалить эту палитру? Вы не можете отменить это."
        }
        "Don't Purge" => "Не удалять",
        "Dot Screen" => "Растр",
        "Double brush" => "Двойная кисть",
        "Downloading…" => "Загрузка…",
        "drag" => "перетащить",
        "draw selection" => "рисовать выбор",
        "Draw With" => "Рисовать с помощью",
        "Drawing Assist off" => "Ассистент рисования выключен",
        "Drawing Assist on" => "Ассистент рисования включён",
        "Drawing Guide off" => "Направляющая рисования выключена",
        "Drawing Guide on" => "Направляющая рисования включена",
        "Drip" => "Капля",
        "Drips" => "Подтеки",
        "Driven Snow" => "Накатанный снег",
        "Dunlin" => "Тупик",
        "duplicate layers" => "дублировать слои",
        "Duplicate the layer" => "Дублировать слой",
        "Dusklight" => "Сумерки",
        "Ease" => "Плавный переход",
        "Easterly" => "Восточный",
        "Ebonwood" => "Эбони",
        "Edit layout" => "Настройка расположения",
        "Edit Layout" => "Редактор раскладки",
        "Edit Text" => "Изменить текст",
        "Elfin Saddle" => "Elfin Saddle",
        "Ellesmere" => "Ellesmere",
        "Elsewhere" => "Везде",
        "Embers" => "Угли",
        "Emerge" => "Проявление",
        "Empty list" => "Нет сохраненных выборов",
        "Enter" => "Enter",
        "Equilateral" => "Равносторонний",
        "Equilateral Triangle" => "Равносторонний треугольник",
        "Erase stroke" => "Стереть штрих",
        "Erasing with the current brush" => "Стирание текущей кистью",
        "Esc" => "Esc",
        "Eskdale" => "Эскдейл",
        "Etna" => "Этна",
        "Evergreen" => "Вечнозелёный",
        "Exemplar" => "Образец",
        "Export {0}" => "Экспортировать {0}",
        "export card" => "карточка экспорта",
        "export check" => "проверка экспорта",
        "Export the whole time-lapse, or a 30-second cut of it." => {
            "Экспортировать весь time-lapse, или 30-секундный отрезок от него."
        }
        "exporting the model" => "экспорт модели",
        "exporting the textures" => "экспорт текстур",
        "Eyedropper Delay" => "Задержка капельницы",
        "Eyedropper: the next touch picks a colour" => "Пипетка: коснитесь, чтобы взять цвет",
        "Face" => "Лицо",
        "Faded Print" => "Выцветший принт",
        "Fairbanks" => "Фэрбанкс",
        "Fairlie" => "Фэрли",
        "Far South" => "Дальний юг",
        "Farmstead" => "Ферма",
        "Fat Nozzle" => "Толстое сопло",
        "Feathers" => "Перья",
        "February" => "февраля",
        "Fennel Top" => "Верхушка фенхеля",
        "Fernhill" => "Фернхилл",
        "Fever" => "Лихорадка",
        "Fig" => "Инжир",
        "File too big for {0}" => "Файл слишком велик для {0}",
        "Files" => "Файлы",
        "Fills" => "Заливки",
        "Filter Layer" => "Слой фильтра",
        "Filter Settings" => "Настройки фильтра",
        "Filter stroke" => "Штрих фильтра",
        "Finch" => "Зяблик",
        "Fine Hair" => "Тонкие волосы",
        "Fine Nozzle" => "Тонкое сопло",
        "Fine Tip" => "Тонкий кончик",
        "Finishing the fill…" => "Завершение заливки…",
        "Fire" => "Огонь",
        "Firecrest" => "Огневка",
        "Fish Scales" => "Чешуя рыб",
        "Fit the canvas" => "Вписать холст",
        "Flames" => "Пламя",
        "Flatten" => "Свести слои",
        "Fledgling" => "Птенчик",
        "Flicks" => "Штрихи",
        "flip canvas horizontally" => "отразить холст по горизонтали",
        "flip canvas vertically" => "отразить холст по вертикали",
        "Flood" => "Заливка области",
        "Flourish" => "Флориш",
        "Flower Power" => "Сила цветов",
        "Flowers" => "Цветы",
        "Flowing Hair" => "Плывучие волосы",
        "Fold" => "Свернуть",
        "Folder" => "Папка",
        "Folder access" => "Доступ к папке",
        "Font" => "Шрифт",
        "Font imported" => "Шрифт импортирован",
        "Fonts" => "Шрифты",
        "Fonts imported" => "Шрифты импортированы",
        "Foreground" => "Передний план",
        "Fork Tail" => "Вильчатый хвост",
        "Forward" => "Вперед",
        "Foxe" => "Фокс",
        "Frame {0}" => "Кадр {0}",
        "Frames" => "Рамки",
        "Frames Per Second" => "Кадров в секунду",
        "Frames saved to timeline" => "Кадры сохранены на шкале времени",
        "Freckles" => "Веснушки",
        "Free some space to keep saving. {0}" => "Освободите место, чтобы продолжить сохранение. {0}",
        "Fresco" => "Фреска",
        "Friarbird" => "Монах",
        "From {0} (not on the plugin list)." => "С {0} (нет в списке плагинов).",
        "From github.com/{0} (not on the plugin list)." => "С github.com/{0} (нет в списке плагинов).",
        "From github.com/{0}." => "С github.com/{0}.",
        "Frost Birch" => "Морозная берёза",
        "Full" => "Полный",
        "Full length" => "Полная длительность",
        "Full screen, or back to a window" => "Переключить полноэкранный режим",
        "gallery open" => "открытие галереи",
        "Gallery Recovery" => "Восстановление галереи",
        "Gannet" => "Баклан",
        "Garnet Rose" => "Гранатовый роза",
        "GitHub has had too many requests from here. Try again in an hour." => {
            "GitHub получил отсюда слишком много запросов. Повторите попытку через час."
        }
        "Glenbrook" => "Гленбрук",
        "Glossy" => "Глянец",
        "Goldcrest" => "Золотистая шапочка",
        "Goldeneye" => "Ястреб-тетеревизна",
        "Goodwill" => "Благодеяние",
        "Grain Editor" => "Редактор зерна",
        "Grain scale" => "Масштаб зерна",
        "Grampian" => "Грампиан",
        "GRAPHICS" => "ГРАФИКА",
        "Gray" => "Серый",
        "Grayish {name}" => "Сероватый оттенок {name}",
        "Grayling" => "Голец",
        "Green Cyan" => "Зеленовато-голубой",
        "Grey Heron" => "Серая цапля",
        "Grey view" => "Серый вид",
        "Grey view, to check values" => "Оттенки серого для проверки тона",
        "Griffin" => "Грифон",
        "Grit" => "Песок",
        "Grit Roll" => "Грубый валик",
        "Groovy" => "Груви",
        "Group is empty" => "Группа пуста",
        "Group is hidden" => "Группа скрыта",
        "Group is selected" => "Выбрана группа",
        "group layers" => "сгруппировать слои",
        "group row" => "строка группы",
        "Grunge Fill" => "Заливка гранж",
        "Guides" => "Руководства",
        "Gumboot" => "Резиновый сапог",
        "Gyrfalcon" => "Сапсан",
        "Hamilton" => "Hamilton",
        "Handbook" => "Руководство",
        "Hard" => "Жёсткий",
        "Hard Blend" => "Жесткое смешивание",
        "Hard Brush" => "Жесткая кисть",
        "Hard Rain" => "Сильный дождь",
        "Hart" => "Hart",
        "Hazelgrove" => "Хейзелгров",
        "Hearts" => "Сердечки",
        "Heavy Metal" => "Тяжелый металл",
        "Hector" => "Hector",
        "Hemp" => "Конопля",
        "Hermit Falls" => "Гермит-Фолс",
        "Hessian" => "Мешковина",
        "HEVC" => "HEVC",
        "Hexagrid" => "Гексасетка",
        "Hide" => "Скрыть",
        "Hide or show the interface" => "Скрыть или показать интерфейс",
        "Highmoor" => "Highmoor",
        "Highpoint" => "Вершина",
        "Hobbs" => "Hobbs",
        "Hold duration" => "Длительность удержания",
        "hold frame length" => "длительность показа кадра",
        "Hold the puck to keep where it copies from" => "Держите диск, чтобы держать там, где он копирует из",
        "Holdencroft" => "Holdencroft",
        "Honeycomb" => "Соты",
        "How many parts radial symmetry makes." => "Сколько частей делает радиальная симметрия.",
        "How many Reference windows may be open at once." => "Сколько окон референса можно открыть одновременно.",
        "Humpback" => "Горбач",
        "Huntly" => "Huntly",
        "Hyacinth" => "Гиацинт",
        "Ibis" => "Ибис",
        "Ice" => "Лёд",
        "Image" => "Изображение",
        "Import a brush library" => "Импортировать библиотеку кистей",
        "Import a file" => "Импортировать файл",
        "Import a photo" => "Импортировать фото",
        "Import Author Photo" => "Импорт фото автора",
        "Import cancelled. No brushes were added." => "Импорт отменён. Кисти не добавлены.",
        "Import fonts" => "Импортировать шрифты",
        "Import image" => "Импортировать изображение",
        "Imported Image" => "Импортированное изображение",
        "Importing" => "Импорт",
        "Importing brushes" => "Импорт кистей",
        "in-between" => "промежуточный кадр",
        "Infinite Plugins" => "Дополнительные плагины",
        "Ink Roll" => "Валик для чернил",
        "Inklet" => "Капля чернил",
        "Insert" => "Вставить",
        "Install" => "Установить",
        "Install from URL" => "Установить по URL",
        "Installed" => "Установлен",
        "Installed: {0}" => "Установлено: {0}",
        "Intensity" => "Интенсивность",
        "Interface look" => "Внешний вид интерфейса",
        "Invergarry" => "Invergarry",
        "invert" => "инверсия",
        "Ironwood" => "Железное дерево",
        "Iso" => "ИСО",
        "It can change your artwork when you tap one of its actions: add layers, name and mark them, set how they show and paint on them, one step undo takes back." => {
            "По нажатию на свои команды плагин может менять работу: добавлять, называть и помечать слои, менять способ их отображения и рисовать на них. Изменения отменяются одним действием."
        }
        "It can read and change the settings of brushes it draws, in a studio of its own." => {
            "Плагин может читать и менять настройки кистей, которыми рисует, в своей студии кистей."
        }
        "It can read and set the brush's colour, size and opacity, read your recent colours and brushes, and choose a brush." => {
            "Плагин может получать и задавать цвет, размер и непрозрачность кисти, просматривать недавние цвета и кисти и выбирать кисть."
        }
        "It can read your artwork: its size, its layers and their pixels." => {
            "Плагин может читать размер работы, её слои и их пиксели."
        }
        "It can show a panel of its own when you tap one of its actions." => {
            "Плагин может показывать свою панель при нажатии на одну из своих команд."
        }
        "It can show a short message." => "Плагин может показывать короткие сообщения.",
        "It can turn the canvas on the screen when you tap one of its actions." => {
            "Плагин может поворачивать холст на экране при нажатии на одну из своих команд."
        }
        "It can't reach your files or the internet." => "У плагина нет доступа к вашим файлам или интернету.",
        "It can't reach your files, your layers or the internet." => {
            "У плагина нет доступа к вашим файлам, слоям или интернету."
        }
        "it couldn't make its window's event loop: {0}" => "не удалось создать цикл событий окна: {0}",
        "it couldn't open its window: {0}" => "не удалось открыть окно: {0}",
        "it crashed in {0} (exception {1})" => "сбой в {0} (исключение {1})",
        "It crashed. It may crash again if you open it now. Share the log so the problem can be found." => {
            "Произошёл сбой. При повторном открытии сбой может повториться. Поделитесь журналом, чтобы помочь найти причину."
        }
        "It goes back to its last reset point, or to how it came. You can't undo this." => {
            "Он возвращается к своей последней точке сброса, или к тому, как он появился. Вы не можете отменить это."
        }
        "It goes from the plugin's textures." => "Оно будет удалено из текстур плагина.",
        "It goes from this set. You can't undo this." => "Он уходит из этого набора, ты не можешь это отменить.",
        "It has more layers than a canvas its size holds ({0})." => {
            "Слоёв больше, чем вмещает холст такого размера ({0})."
        }
        "It is open in another ProCraft window. Close it there first." => {
            "Работа открыта в другом окне ProCraft. Сначала закройте её там."
        }
        "It isn't a PSD, or it's damaged." => "Это не PSD или файл повреждён.",
        "It may close again if you open it now. Share the log so the problem can be found." => {
            "При повторном открытии приложение может снова закрыться. Поделитесь журналом, чтобы помочь найти причину."
        }
        "it stopped" => "работа остановлена",
        "It takes the place of {0}, keeping what was set." => "Заменяет {0}, сохраняя настройки.",
        "It was kept {0}, before the artwork was last opened or cropped. The version you have now is kept in its place, so restoring again brings it back." => {
            "Она была сохранена {0} до последнего открытия или вырезания рисунка. Версия, которую вы имеете сейчас, сохранена на своем месте, так что восстановление вновь вернет ее обратно."
        }
        "Italic Nib" => "Курсивное перо",
        "Its {0} artworks go with it. {1}" => "Все {0} работы в этом стеке также будут удалены. {1}",
        "Its {0} artworks go with it. This can't be undone." => {
            "Вместе со стопкой удалятся все работы в ней ({0}). Это действие нельзя отменить."
        }
        "Its 1 artwork goes with it. {0}" => "Художественные работы в этом стеке также будут удалены. {0}",
        "Its canvas is larger than this computer can hold." => "Этот компьютер не поддерживает холст такого размера.",
        "its file didn't read back as written" => "Не удалось проверить содержимое сохраненного слоя.",
        "Its new version can do something its old one couldn't. Update it from its page." => {
            "Новая версия может делать то, чего не могла старая. Обновите плагин на его странице."
        }
        "its pipelines failed on this graphics backend, and it couldn't start itself again" => {
            "не удалось создать конвейеры отрисовки или перезапустить приложение с этой графической системой"
        }
        "Its settings go back to how it came. It can't be undone." => {
            "Его настройки возвращаются к тому, как он появился. Его нельзя отменить."
        }
        "Its settings go with it." => "Его настройки тоже будут удалены.",
        "its window's event loop stopped: {0}" => "цикл событий окна остановлен: {0}",
        "Jackdaw" => "Скворец",
        "Jagged Brush" => "Зубчатая кисть",
        "January" => "января",
        "July" => "июля",
        "June" => "июня",
        "just now" => "только что",
        "Justify" => "Обоснование",
        "Kaze" => "Kaze",
        "Keep Paint Moved Off Canvas" => "Сохранять рисунок за пределами холста",
        "Keep the artwork" => "Сохранить работу",
        "Keep Them On" => "Держать плагины включенными",
        "keeping a brush's big picture" => "сохранение большого изображения кисти",
        "keeping a brush's grain" => "сохранение зерна кисти",
        "keeping a brush's preview" => "сохранение образца кисти",
        "keeping a layer's unreadable file" => "сохранение нечитаемого файла слоя",
        "keeping a plugin's brushes" => "сохранение кистей плагина",
        "keeping a profile" => "сохранение профиля",
        "keeping the brushes" => "сохранение кистей",
        "keeping the brushes seen" => "сохранение просмотренных кистей",
        "keeping the log" => "сохранение журнала",
        "keeping the order" => "сохранение порядка",
        "keeping the package's preview" => "сохранение предварительного просмотра пакета",
        "keeping the photo" => "сохранение фото",
        "keeping the plugins' brushes given" => "сохранение кистей из плагинов",
        "keeping the signature" => "сохранение подписи",
        "Keeps your artworks and time-lapse videos in a folder you pick, such as one a sync app keeps the same on your other devices, and brings in what changed there." => {
            "Сохраняет работы и видеозаписи таймлапса в выбранную папку, например в синхронизируемую между устройствами, и импортирует появившиеся там изменения."
        }
        "Kerguelen" => "Kerguelen",
        "Keyboard" => "Клавиатура",
        "Kingsley" => "Kingsley",
        "Kinship" => "Родство",
        "Kitehill" => "Кайтхилл",
        "label layer" => "пометить слой",
        "Lake Mirror" => "Lake Mirror",
        "Language" => "Язык",
        "Lasso fill" => "Заливка лассо",
        "Lasso fill, a paper for each artwork, the Solo and Trace layer views, filter layers and colour panel extras, each with a switch of its own." => {
            "Заливка лассо, бумага для каждой работы, режимы изолированного просмотра и просмотра контуров, фильтрующие слои и дополнительные функции панели цветов — каждая функция включается отдельно."
        }
        "Last reset point: {0}" => "Последняя точка восстановления: {0}",
        "Last update: {0}" => "Последнее обновление: {0}",
        "Laurel" => "Лавр",
        "Layer" => "Слой",
        "Layer Actions" => "Действия слоя",
        "Layer cleared" => "Слой очищен",
        "Layer copied" => "Слой скопирован",
        "Layer cut" => "Слой вырезан",
        "Layer is locked" => "Слой заблокирован",
        "layer opacity" => "непрозрачность слоя",
        "Layouts" => "Макеты",
        "Leading" => "Межстрочный интервал",
        "Leather" => "Кожа",
        "Leave Without Saving" => "Выйти без сохранения",
        "Leaving without saving loses the changes made since it was last saved." => {
            "При выходе без сохранения изменения после последнего сохранения будут потеряны."
        }
        "Leaving without saving loses this artwork." => "При выходе без сохранения эта работа будет потеряна.",
        "Legacy" => "Классические кисти",
        "Legionary" => "Легионер",
        "Lens Dust" => "Пыль линзы",
        "Leopard" => "Леопард",
        "Lestrade" => "Lestrade",
        "Lethe" => "Lethe",
        "Leura" => "Leura",
        "Lexi" => "Лекси",
        "library pinch" => "щипок в библиотеке",
        "Lichen" => "Лишайник",
        "Light {name}" => "Светлый оттенок {name}",
        "Light Gray" => "Светло-серый",
        "Lightbrush" => "Световая кисть",
        "Lightleak" => "Фотоблик",
        "Lightpen" => "Световая ручка",
        "Limehouse" => "Лаймхаус",
        "Limestone" => "Известняк",
        "Linear Height" => "Линейная высота",
        "Link copied" => "Ссылка скопирована",
        "Little Cedar" => "Маленький кедр",
        "Little Crow" => "Маленький ворон",
        "Livingstone" => "Ливингстон",
        "load selection" => "загрузить выделение",
        "lock layer" => "заблокировать слой",
        "Lock layer" => "Заблокировать слой",
        "lock Layer Group" => "заблокировать группу слоёв",
        "Lock Layer Group" => "Заблокировать группу слоёв",
        "Longstone" => "Лонгстоун",
        "Looking for lost or corrupted artworks" => "Поиск потерянных и повреждённых работ",
        "Loop" => "Цикл",
        "Lorelei" => "Лорелей",
        "Low" => "Низкое",
        "Lundy" => "Ланди",
        "Lunetta" => "Лунетта",
        "Lyceum" => "Лицей",
        "Lyonesse" => "Лионесс",
        "Mad Splashes" => "Безумные брызги",
        "Made by {0}" => "Автор: {0}",
        "Magenta Pink" => "Пурпурно-розовый",
        "Magnetics off" => "Привязка к направлению выключена",
        "Magnetics on" => "Привязка к направлению включена",
        "Make" => "Создать",
        "Make a set with +, then brushes in it." => "Создайте набор кнопкой \"+\", а затем добавьте в него кисти.",
        "Making and opening videos needs ffmpeg: install it from your system's packages." => {
            "Для создания и открытия видео нужен ffmpeg. Установите его из пакетов вашей системы."
        }
        "making the folder" => "создание папки",
        "making the picture" => "создание картины",
        "making the video ({0}%)" => "создание видео ({0}%)",
        "Mansfield" => "Мэнсфилд",
        "Marble" => "Мрамор",
        "March" => "марта",
        "Marker Roll" => "Роллер-маркер",
        "Marlborough" => "Марлоборо",
        "Mask hardness" => "Жёсткость маски",
        "Matchbox" => "Коробок спичек",
        "Matchman" => "Матчмен",
        "Matte" => "Матовый",
        "Maximal" => "Максимум",
        "May" => "мая",
        "Mayfield" => "Мейфилд",
        "Meadowgrass" => "Луговая трава",
        "Medium Blend" => "Средняя растушёвка",
        "Medium Brush" => "Средняя кисть",
        "Medium Hard Airbrush" => "Средний жесткий аэрограф",
        "Medium Hard Blend" => "Средняя жесткая растушёвка",
        "Medium Hard Brush" => "Средняя жесткая кисть",
        "Medium Nozzle" => "Среднее сопло",
        "Membrane" => "Мембрана",
        "merge down" => "объединить с нижним",
        "merge layers" => "объединить слои",
        "merge mask" => "применить маску",
        "Merge Mask" => "Применить маску",
        "Merlin" => "Мерлин",
        "Merriwa" => "Меррива",
        "Mesh is hidden" => "Сетка скрыта",
        "Mesh is locked" => "Сетка заблокирована",
        "Metallic Editor" => "Редактор металлика",
        "Mimosa" => "Мимоза",
        "Mintleaf" => "Мятный лист",
        "Mirrin" => "Миррин",
        "Mirror overlap" => "Перекрытие отражений",
        "Mosaic" => "Мозаика",
        "Moss" => "Мох",
        "Mossbank" => "Моссбанк",
        "Most downloaded" => "Самые скачиваемые",
        "Mountain" => "Горы",
        "Mountain Laurel" => "Горная лаврендия",
        "Move a pixel" => "Переместить пиксель",
        "move layer" => "переместить слой",
        "move layers" => "переместить слои",
        "move pictures" => "переместить картинки",
        "MP4 video" => "Видео MP4",
        "Multi" => "Несколько",
        "naming the stack" => "присвоение имени стопке",
        "Narwhal" => "Нарвал",
        "Nautilus" => "Наутилус",
        "Nearest neighbor" => "Ближайший сосед",
        "Nebula" => "Туманность",
        "Network" => "Сеть",
        "Network: {0}" => "Сеть: {0}",
        "Network: {0} and {1} more" => "Сеть: {0} и {1} больше",
        "new layer" => "новый слой",
        "Newsprint" => "Газетная бумага",
        "Nighthawk" => "Ночной сокол",
        "Nightlife" => "Ночной город",
        "Nimbus" => "Нимб",
        "no app can take it" => "ни одно приложение не может взять его",
        "No brush QR codes could be read in this picture." => {
            "На этом изображении не удалось прочитать ни одного QR-кода кисти."
        }
        "no camera app is available" => "нет приложения камеры доступно",
        "No camera is available." => "Камера недоступна.",
        "No community plugins yet. Browse the plugin store, or import a .craft-plugin file." => {
            "Плагинов сообщества пока нет. Загляните в магазин плагинов или импортируйте файл .craft-plugin."
        }
        "No graphics backend could draw the window.\n\n{0}\n\nUpdating the graphics driver may help. ProCraft's log is {1}" => {
            "Ни одна графическая система не смогла отрисовать окно.\n\n{0}\n\nПопробуйте обновить графический драйвер. Журнал ProCraft: {1}"
        }
        "no model" => "нет модели",
        "no model in the zip" => "в ZIP нет модели",
        "No plugins for this app yet." => "Для этого приложения пока нет плагинов.",
        "No plugins found." => "Плагины не найдены.",
        "no room for more layers" => "нет места для дополнительных слоев",
        "no such graphics backend" => "нет такой графической системы",
        "no such set" => "нет такого набора",
        "No updates found." => "Обновления не найдены.",
        "Noise Brush" => "Кисть шума",
        "Non-Metallic" => "Без металлика",
        "non-uniform transform" => "непропорциональная трансформация",
        "none given" => "не указано",
        "Nori" => "Нори",
        "not a picture, an artwork, a PSD, a PDF, brushes or a palette{0}" => {
            "не распознаны изображение, работа, PSD, PDF, кисти или палитра{0}"
        }
        "Not available on this device" => "Недоступно на этом устройстве",
        "Not enough storage" => "Недостаточно места в хранилище",
        "Not enough storage: free some space to keep saving" => {
            "Освободите место в хранилище, чтобы продолжить сохранение"
        }
        "Not every artwork can be shown" => "Не каждое произведение искусства может быть показано",
        "Notable" => "Заметный",
        "Nothing from the plugin list is installed." => "Ничего из списка плагинов не установлено.",
        "Nothing is drawn there." => "Здесь ничего не нарисовано.",
        "Nothing is waiting to be installed." => "Нет ничего, ожидающего установки.",
        "Nothing recorded yet" => "Записей пока нет",
        "nothing to read" => "ничего не читать",
        "Nothing was found at that address." => "По этому адресу ничего не найдено.",
        "noting the artwork being opened" => "запись сведений об открываемой работе",
        "noting the folder" => "запись сведений о папке",
        "November" => "ноября",
        "Numbat" => "Нумбат",
        "OBJ" => "OBJ",
        "Oblongo" => "Облонго",
        "Oceans" => "Океаны",
        "October" => "октября",
        "Old Brush" => "Старая кисть",
        "Old Harbour" => "Старый порт",
        "Old Paper" => "Старая бумага",
        "Old Skin" => "Старая кожа",
        "Olympus" => "Olympus",
        "One Shot" => "Один раз",
        "Onion skin frames" => "Кадры кальки",
        "Onion skin opacity" => "Непрозрачность кальки",
        "Only https addresses can be used." => "Можно использовать только https-адреса.",
        "Only the plugins that come with ProCraft run. Turn it off to use plugins from anywhere else." => {
            "Запускаются только плагины, поставляемые с ProCraft. Выключите это, чтобы использовать плагины из любого другого источника."
        }
        "Op Art" => "Оп-арт",
        "opacity by speed" => "непрозрачность по скорости",
        "Open All" => "Развернуть всё",
        "Open Anyway" => "Всё равно открыть",
        "Open group" => "Открытая группа",
        "Open or import" => "Открыть или импортировать",
        "opening a layer" => "открытие слоя",
        "Opening a PDF needs pdftoppm: install poppler-utils from your system's packages." => {
            "Для открытия PDF нужен pdftoppm. Установите пакет poppler-utils из пакетов вашей системы."
        }
        "opening the artwork again" => "повторное открытие работы",
        "opening the file" => "открытие файла",
        "opening the model" => "открытие модели",
        "Orange" => "Оранжевый",
        "Orbweaver" => "Паук-кругопряха",
        "Overlapping UV Coordinates" => "Перекрывающиеся UV-координаты",
        "owner/name or https://…" => "owner/name или https://…",
        "Oxbow" => "Оксбоу",
        "Pack too big for {0}" => "Пакет слишком велик для {0}",
        "Padstow" => "Padstow",
        "Paint moved past the canvas's edge stays with its layer, to bring back later. Off, it is cut off." => {
            "То, что вы переместите за пределы холста, останется в слое. Позже это можно вернуть. Если отключить настройку, всё за краем холста обрезается."
        }
        "Paint stroke" => "Нарисовать штрих",
        "Painting on this model may not go as expected because of:\n" => {
            "При рисовании на этой модели возможны проблемы:\n"
        }
        "Painting on this model may not go as expected because of:\n{0}" => {
            "При рисовании на этой модели возможны проблемы:\n{0}"
        }
        "Painting with the current brush" => "Рисование текущей кистью",
        "Palette added." => "Палитра добавлена.",
        "Palette from image" => "Палитра из изображения",
        "Palm Husk" => "Кокосовая оболочка",
        "Pan" => "Сдвиг холста",
        "Pan down" => "Сдвинуть холст вниз",
        "Pan left" => "Сдвинуть холст влево",
        "Pan right" => "Сдвинуть холст вправо",
        "Pan up" => "Сдвинуть холст вверх",
        "Panels that float, snap to the edges and to each other, fold to a tab and make room for the canvas, and bars you move anywhere, kept for each way the screen turns." => {
            "Плавающие панели, привязка к краям и друг к другу, сворачивание во вкладку и освобождение места для холста; панели можно перемещать в любом месте. Расположение сохраняется отдельно для каждой ориентации экрана."
        }
        "Pangolin" => "Панголин",
        "Pansy" => "Фиалка",
        "Part of the time-lapse is missing from the artwork" => "В работе отсутствует часть записи таймлапса",
        "Part of the time-lapse is missing from the artwork." => "В работе отсутствует часть записи таймлапса.",
        "particles" => "частицы",
        "paste" => "вставить",
        "Pastoral" => "Пастораль",
        "Pause" => "Пауза",
        "Pebbles" => "Галька",
        "Pen buttons" => "Кнопки пера",
        "Pen strokes erase while the second pen button is held down" => {
            "Штрихи пером стирают при зажатой второй кнопке пера"
        }
        "Per frame color palette" => "Палитра для каждого кадра",
        "Perspective guide on or off" => "Переключить направляющую перспективы",
        "Petrel" => "Тупик",
        "Pheasant" => "Фазан",
        "pick layer" => "выбрать слой",
        "Picked layers take one opacity together, paste goes into masks and the eyedropper picks from a layer; grid and paper fills; and effects, each with a switch of its own." => {
            "Для выбранных слоёв действует общая непрозрачность; можно вставлять в маски, брать цвет с отдельного слоя, заливать слой сеткой или текстурой бумаги и применять эффекты — каждую функцию можно включать отдельно."
        }
        "Picking color from active layer" => "Выбор цвета с активного слоя",
        "Picture" => "Изображение",
        "pictures" => "изображения",
        "Pictures" => "Изображения",
        "Pictures and videos" => "Изображения и видео",
        "Pierrot" => "Pierrot",
        "Pin Oak" => "Дуб болотный",
        "Pin to Top" => "Поверх остальных",
        "Pine" => "Сосна",
        "Ping-Pong" => "Туда и обратно",
        "Pink" => "Розовый",
        "Pink Red" => "Розово-красный",
        "Pinstripe" => "Полоска",
        "Play" => "Воспроизвести",
        "Plover" => "Чибис",
        "plugin selection" => "выбор плагина",
        "Plugin store" => "Магазин плагинов",
        "Plugins can do anything ProCraft can do, including reading and changing your artworks, and use the internet once you let each one. Only turn on plugins from people you trust." => {
            "Плагины могут делать все, что может ProCraft, включая чтение и изменение ваших рисунков, и использовать Интернет, как только вы позволите каждому из них. Только включайте плагины от людей, которым вы доверяете."
        }
        "Plugins from anywhere else can run. They can do anything ProCraft can do." => {
            "Плагины из любого другого источника могут запускаться. Они могут делать все, что может ProCraft."
        }
        "Plugins from outside the app will run." => "Плагины вне приложения будут работать.",
        "PM" => "ПП",
        "Polar Lights" => "Полярное сияние",
        "Polygons" => "Полигоны",
        "Polyline" => "Ломаная",
        "Pomona" => "Pomona",
        "Pop-up palette" => "Всплывающая палитра",
        "Portside" => "Порт",
        "Previous colour" => "Предыдущий цвет",
        "Primary" => "Основной",
        "Private" => "Приватный",
        "ProCraft artwork" => "Работа ProCraft",
        "ProCraft can't draw" => "ProCraft не может отрисовать холст",
        "ProCraft closed unexpectedly while these plugins were on: {0}. Start with them turned off? You can turn each on again on the Plugins page." => {
            "ProCraft неожиданно закрылся, когда были включены следующие плагины: {0}. Начните с отключенных? Вы можете включить их снова на странице Плагины."
        }
        "ProCraft closed while opening this artwork" => "ProCraft закрылся при открытии этой работы",
        "ProCraft draws with it from its next start. Automatic takes the graphics card, unless it is an old or entry-level one and the computer's own graphics are recent." => {
            "Настройка вступит в силу после перезапуска ProCraft. Автоматический выбор предпочитает дискретную видеокарту. Если она старая или маломощная, а встроенная графика современная, используется встроенная."
        }
        "ProCraft Pencil" => "Карандаш ProCraft",
        "ProCraft plugins" => "Плагины ProCraft",
        "ProCraft starts again, with the artwork as it was last saved." => {
            "ProCraft перезапустится с последней сохранённой версией работы."
        }
        "ProCraft stopped" => "Работа ProCraft остановлена",
        "ProCraft stopped: {0}.{1}\n\nIts log is {2}" => "Работа ProCraft остановлена: {0}.{1}\n\nЖурнал: {2}",
        "ProCraft.brushLibrary" => "ProCraft.brushLibrary",
        "Protea" => "Протея",
        "Puffin" => "Тупик",
        "Pulse" => "Пульс",
        "Purge" => "Удалить запись",
        "Purple" => "Фиолетовый",
        "Pyramid blending" => "Смешивание по пирамиде",
        "Quadrilateral" => "Четырёхугольник",
        "Quagga" => "Квагга",
        "Quartzite" => "Кварцит",
        "Quetzal" => "Квецаль",
        "QuickShape Delay" => "QuickShape Задержка",
        "Quicksilver" => "Ртуть",
        "Quinn" => "Quinn",
        "Quorn" => "Quorn",
        "R and drag" => "Зажмите R и перетащите",
        "Rad" => "Рад",
        "Rain" => "Дождь",
        "Rain Delay" => "Задержка дождя",
        "Randomise in the brush studio, a sound as you draw, a pressure for your finger, strokes moved off the pen tip and QuickShape curves, each with a switch of its own." => {
            "Случайная настройка кисти в Студии кистей, звуки рисования, нажим пальцем, смещение штриха относительно наконечника и кривые автофигур — каждая функция включается отдельно."
        }
        "Ranger" => "Рейнджер",
        "Rapid Undo Delay" => "Задержка быстрой отмены",
        "Rasmus Roll" => "Rasmus Roll",
        "rasterize" => "растрировать",
        "Rasterize" => "Растрировать",
        "Rasterize text?" => "Растеризовать текст?",
        "reading" => "чтение",
        "reading a layer" => "чтение слоя",
        "reading a layer's store" => "чтение данных слоя",
        "reading the artwork" => "чтение работы",
        "reading the layers" => "чтение слоёв",
        "reading the model's textures" => "чтение текстур модели",
        "reading the picture" => "чтение изображения",
        "Reading the plugin list…" => "Чтение списка плагинов…",
        "reading the time-lapse" => "чтение таймлапса",
        "reading undo history" => "чтение истории отмены",
        "Reading…" => "Чтение…",
        "recent artwork" => "последняя работа",
        "Recently listed" => "Недавно добавленные",
        "Recently updated" => "Недавно обновлённые",
        "Recolour" => "Перекрасить",
        "Recording" => "Запись",
        "Red Orange" => "Красно-оранжевый",
        "Redo {0}" => "Повторить: {0}",
        "Redstart" => "Зимородок",
        "Reed" => "Тростник",
        "Reeds" => "Камыши",
        "reference bars" => "панели референса",
        "Reference layer" => "Референсный слой",
        "reference layer off" => "референсный слой выключен",
        "reference layer on" => "референсный слой включён",
        "Releases" => "Версии",
        "reload selection" => "перезагрузить выбор",
        "Remove {0}?" => "Удалить {0}?",
        "Remove this plugin?" => "Удалить этот плагин?",
        "Removed core plugins" => "Удалённые встроенные плагины",
        "rename layer" => "переименовать слой",
        "Rename Layout" => "Переименовать раскладку",
        "Rename library" => "Переименование библиотеки",
        "renaming the artwork" => "переименование работы",
        "rendering the model" => "отрисовка модели",
        "Repeating Textures" => "Повторяющиеся текстуры",
        "replace material map content" => "заменить карту материала",
        "Repository: " => "Репозиторий: ",
        "Reptile" => "Рептилия",
        "Resample canvas" => "Пересчитать пиксели холста",
        "Reset brush will bring it back to how it is now. You can't undo this." => {
            "Сброс кисти вернет ее в то состояние, в котором она находится сейчас. Вы не можете отменить это."
        }
        "Reset brush?" => "Сбросить настройки кисти?",
        "Reset Position" => "Вернуть на место",
        "Resize" => "Изменить размер",
        "Restore" => "Восстановить",
        "Restore brush libraries" => "Восстановление библиотек кистей",
        "Restore the earlier version of “{0}”?" => "Восстановить предыдущую версию «{0}»?",
        "Restricted mode" => "Ограниченный режим",
        "Restricted mode is on, so plugins from outside the app don't run. Turn it off at the top of this page to use this one." => {
            "Ограниченный режим включен, так что плагины вне приложения не работают. Отключите его в верхней части этой страницы, чтобы использовать этот."
        }
        "Restricted mode is on, so plugins from outside the app don't run. Turn it off on the Plugins page to use this one." => {
            "Ограниченный режим включён, поэтому плагины вне приложения не работают. Отключите его на странице «Плагины», чтобы использовать этот."
        }
        "Restricted mode is on: turn it off on the Plugins page to use this plugin." => {
            "Ограниченный режим включён: отключите его на странице Плагины, чтобы использовать этот плагин."
        }
        "Restricted mode is on. Turn it off to update plugins." => {
            "Ограниченный режим включён. Отключите его, чтобы обновлять плагины."
        }
        "Retro Lines" => "Ретро-линии",
        "Retro Stipple" => "Ретро-пуантизм",
        "RGB" => "RGB",
        "Ribbon" => "Лента",
        "Ringwood" => "Ringwood",
        "Ripples" => "Рябь",
        "Ripsaw" => "Пила",
        "River Silt" => "Речной ил",
        "Rolling" => "Перекатывание",
        "Rolling the pen's barrel turns Liquify's twirl" => {
            "Вращение пера вокруг оси изменяет завихрение инструмента «Пластика»."
        }
        "Rookwood" => "Rookwood",
        "Rosedale" => "Rosedale",
        "Rosette" => "Розетка",
        "Rough Skin" => "Грубая кожа",
        "Rough Wall" => "Шершавая стена",
        "Roughness Editor" => "Редактор шероховатости",
        "Rubber Stamp" => "Резиновый штамп",
        "Russet" => "Ржаво-коричневый",
        "Rusted" => "Ржавчина",
        "Rusted Decay" => "Ржавый распад",
        "Sandpaper" => "Наждачная бумага",
        "Sandstone" => "Песчаник",
        "Save as" => "Сохранить как",
        "Save Layout" => "Сохранить макет",
        "Save to device" => "Сохранить на устройство",
        "Save to Gallery" => "Сохранить в галерею",
        "Saved {0} of {1} to Gallery" => "Сохранено в галерею: {0} из {1}",
        "Saved to Gallery" => "Сохранено в галерею",
        "saved to timeline" => "сохранено на хронологию",
        "saving" => "сохранение",
        "saving a layer" => "сохранение слоя",
        "saving a layer's store" => "сохранение данных слоя",
        "saving the model" => "сохранение модели",
        "saving the time-lapse" => "сохранение тайм-лэпа",
        "Scratch Fill" => "Царапанье",
        "Scratched Metal" => "Царапины на металле",
        "Screen (blend mode)" => "Экран",
        "Screen Tone" => "Скринтон",
        "Screentone Fill" => "Растровая заливка",
        "Scribbles" => "Каляки",
        "Script" => "Курсив",
        "Sea Cadet" => "Си Кадет",
        "Sea Foam" => "Морская пена",
        "Sea Mallow" => "Морской мальва",
        "Search plugins" => "Поиск плагинов",
        "Secondary" => "Дополнительный",
        "Seeds" => "Семена",
        "select all layers" => "выбрать все слои",
        "select layer" => "выбрать слой",
        "select layer contents" => "выделить содержимое слоя",
        "select material layer" => "выбрать слой материала",
        "select meshes" => "выбрать сетки",
        "Selection {0}" => "Выделение {0}",
        "Selection reloaded" => "Загрузить сохраненный выбор",
        "Selection Threshold {0}" => "Порог выделения {0}",
        "Selection Threshold {0}%" => "Порог выделения {0}%",
        "September" => "сентября",
        "Serendipity" => "Серендипити",
        "Set Action" => "Назначить действие",
        "Set to current color" => "Заменить текущим цветом",
        "Several layers are chosen" => "Выбрано несколько слоёв",
        "Severn" => "Северн",
        "Shaggybark" => "Шершавая кора",
        "Shale Brush" => "Кисть сланец",
        "Shannon" => "Шеннон",
        "Shape Editor" => "Редактор формы",
        "Share {0}" => "Поделиться: {0}",
        "Share as {0}" => "Поделиться в формате {0}",
        "Share layers as PNG files" => "Поделиться слоями в PNG",
        "Share library" => "Общая библиотека",
        "Share Log" => "Поделиться журналом",
        "Share textures as PNG files" => "Поделиться текстурами в PNG",
        "Shared" => "Общий",
        "Shift" => "Shift",
        "Shoestring" => "Шнурок",
        "Shorewalker" => "Шорволкер",
        "Short Hair" => "Короткий волос",
        "Show all libraries" => "Показать все библиотеки",
        "Show environment" => "Показать окружение",
        "Show Hidden" => "Показать скрытые",
        "Show installed only" => "Только установленные",
        "Show Keyboard" => "Показать клавиатуру",
        "Showing {0} plugins" => "Показано плагинов: {0}",
        "Showing 1 plugin" => "Показан 1 плагин",
        "Showy Orchid" => "Яркая орхидея",
        "Silver Birch" => "Серебристая берёза",
        "Single" => "Один",
        "Skin Pores" => "Поры кожи",
        "Sky Blue" => "Небесно-голубой",
        "Slide on the canvas to adjust" => "Слайд на холсте, чтобы отрегулировать",
        "Smaller by 1%" => "Уменьшить на 1%",
        "Smaller by 10%" => "Уменьшить на 10%",
        "Smaller by 5%" => "Уменьшить на 5%",
        "Smaller or bigger by 1%" => "Изменить размер на 1%",
        "Smoky Quartz" => "Дымчатый кварц",
        "Smudge stroke" => "Растушевать штрих",
        "Smudging with the current brush" => "Растушёвка текущей кистью",
        "Snapped to a circle" => "Штрих преобразован в круг",
        "Snapped to a curve" => "Штрих преобразован в кривую",
        "Snapped to a line" => "Штрих преобразован в линию",
        "Snapped to a polyline" => "Штрих преобразован в ломаную",
        "Snapped to a quadrilateral" => "Штрих преобразован в четырёхугольник",
        "Snapped to a rectangle" => "Штрих преобразован в прямоугольник",
        "Snapped to a square" => "Штрих преобразован в квадрат",
        "Snapped to a triangle" => "Штрих преобразован в треугольник",
        "Snapped to an arc" => "Штрих преобразован в дугу",
        "Snapped to an ellipse" => "Штрих преобразован в эллипс",
        "Snapped to an equilateral triangle" => "Штрих преобразован в равносторонний треугольник",
        "Snapping off" => "Привязка выключена",
        "Snapping on" => "Привязка включена",
        "Snow Aster" => "Снежная астра",
        "Snowberry" => "Снежноягода",
        "Snowflakes" => "Снежинки",
        "Soft" => "Мягкий",
        "Soft Blend" => "Мягкое смешивание",
        "Soft Brush" => "Мягкая кисть",
        "Solid Fill" => "Сплошная заливка",
        "Some files are still in use. Try again in a moment." => {
            "Некоторые файлы ещё используются. Повторите попытку через несколько секунд."
        }
        "some plugins" => "некоторые плагины",
        "something went wrong" => "произошла ошибка",
        "Sooty" => "Сажа",
        "Sort by" => "Сортировка",
        "Space" => "Пробел",
        "Sparrowhawk" => "Пустельга",
        "Spearmint" => "Перечная мята",
        "Speedway" => "Скоростная трасса",
        "Spicule" => "Шип",
        "Splatter" => "Разбрызгивание",
        "Squall Bay" => "Сквал Бэй",
        "Square" => "Квадрат",
        "Stabilisation" => "Стабилизация",
        "Stamp" => "Штамп",
        "Stars" => "Звезды",
        "Start with plugins off?" => "Начать с плагинами выключены?",
        "Stay" => "Оставить",
        "Steel Wool" => "Стальная вата",
        "Steeples" => "Шпили",
        "Stipple" => "Пуантизм",
        "Stone Wall" => "Каменная стена",
        "Stopped: what it was doing was cancelled." => "Работа остановлена: действие отменено.",
        "Storage folder" => "Папка хранения",
        "Storage full" => "Хранилище заполнено",
        "Strawflower" => "Костерница",
        "Stray Light" => "Блуждающий свет",
        "Streaks" => "Полосы",
        "Stubble" => "Щетина",
        "Stucco" => "Штукатурка",
        "Studio" => "Студия",
        "Studio Pen" => "Студийная ручка",
        "Style" => "Стиль",
        "Sunbird" => "Солнечная птица",
        "Sunrise" => "Рассвет",
        "Support the author" => "Поддержать автора",
        "SVG" => "SVG",
        "Swallow" => "Ласточка",
        "Swap the colours" => "Поменять цвета местами",
        "Switched off: it asked for too much memory." => "Отключён: запросил слишком много памяти.",
        "Switched off: it can't run on this device." => "Отключён: не работает на этом устройстве.",
        "Switched off: it crashed." => "Отключён из-за сбоя.",
        "Switched off: it gave an answer that makes no sense." => "Отключён: вернул недопустимый результат.",
        "Switched off: it stopped the graphics driver." => "Отключён: вызвал сбой графического драйвера.",
        "Switched off: it took too long." => "Отключён: превышено время выполнения.",
        "Symmetry: {0}" => "Симметрия: {0}",
        "System" => "Системный",
        "Taken off the plugin list on {0}: {1}" => "Убран из списка плагинов ({0}): {1}",
        "Tamarina" => "Tamarina",
        "Tanglewood" => "Заросли",
        "Tanner" => "Кожевник",
        "Tavira" => "Tavira",
        "Technical Pen" => "Техническое перо",
        "Text editing" => "Редактирование текста",
        "Text Outline" => "Контур текста",
        "That isn't a web address or a GitHub repository." => "Это не веб-адрес и не репозиторий GitHub.",
        "The animation could not be exported." => "Не удалось экспортировать анимацию.",
        "the app's permission to the folder was taken back" => "у приложения отозван доступ к папке",
        "the artwork changed while it was exported" => "работа изменилась во время экспорта",
        "The artwork couldn't be exported." => "Не удалось экспортировать работу.",
        "The artwork couldn't be shared." => "Художественные работы нельзя было поделиться.",
        "The artworks couldn't be shared." => "Художественные произведения не могли быть поделены.",
        "The brush couldn't be exported." => "Не удалось экспортировать кисть.",
        "The brush library couldn't be kept." => "Не удалось сохранить библиотеку кистей.",
        "The brush library couldn't be kept. The storage may be full." => {
            "Не удалось сохранить библиотеку кистей. Возможно, хранилище заполнено."
        }
        "The built-in reader only approximates these settings in {0} of these {1} brushes: {2}." => {
            "Встроенное чтение приближает эти настройки только в {0} из {1} кистей: {2}."
        }
        "The built-in reader only approximates these settings in 1 of these {0} brushes: {1}." => {
            "Встроенный считыватель приближает эти настройки только в 1 из этих {0} кистей: {1}."
        }
        "The built-in reader only approximates these settings in these brushes: {0}." => {
            "Встроенное чтение только приближает эти настройки в этих кистях: {0}."
        }
        "The built-in reader only approximates these settings in this brush: {0}." => {
            "Встроенное чтение только приближает эти настройки в этой кисти: {0}."
        }
        "The canvas couldn't be cropped, most likely for lack of graphics memory. Nothing was changed." => {
            "Не удалось обрезать холст. Возможно, не хватает видеопамяти. Холст остался без изменений."
        }
        "the canvas is not shown yet" => "холст ещё не показан",
        "The canvas isn't ready for a filter yet." => "Холст ещё не готов к применению фильтра.",
        "The canvas shows smoothed between its pixels however far it is zoomed in, on the screen alone." => {
            "Холст показывает сглаженное между его пикселями, как бы далеко он не был увеличен, только на экране."
        }
        "The download was sent somewhere it may not go." => "Загрузка была перенаправлена в недопустимое место.",
        "The downloaded file doesn't match its release." => "Загруженный файл не соответствует своему выпуску.",
        "The downloaded file isn't the size its release says." => {
            "Размер загруженного файла не совпадает с указанным в выпуске."
        }
        "The export stopped responding and was cancelled. Try again, or restart the app." => {
            "Экспорт перестал отвечать и был отменён. Попробуйте ещё раз или перезапустите приложение."
        }
        "The eyedropper reads the current layer alone, not the canvas as it shows." => {
            "Капельница читает только текущий слой, а не полотно, как она показывает."
        }
        "The eyedropper reads the pictures laid round the canvas where they lie." => {
            "Пипетка берёт цвет и с картинок, разложенных вокруг холста, там, где они лежат."
        }
        "The file picker gave no file." => "Файл не выбран.",
        "The file was exported, but it couldn't be offered to other apps." => {
            "Файл экспортирован, но передать его другим приложениям не удалось."
        }
        "the folder can't be read" => "не удалось прочитать папку",
        "the folder can't rename {0}" => "в папке не удалось переименовать {0}",
        "the folder is gone" => "папка больше недоступна",
        "the folder isn't kept as one" => "папка не хранится целиком",
        "the folder's permission" => "разрешение на доступ к папке",
        "the frames differ in size" => "кадры различаются по размеру",
        "the GPU record" => "журнал GPU",
        "The graphics device stopped" => "Графическое устройство остановилось",
        "the graphics device stopped, and it couldn't start itself again" => {
            "графическое устройство остановилось, перезапуск не удался"
        }
        "the graphics device was lost" => "потеряна связь с графическим устройством",
        "The graphics stopped working" => "Сбой графической системы",
        "The graphics stopped working and were started again. The artwork hadn't been saved yet, so its layers start again empty." => {
            "Графическая система перезапущена после сбоя. Работа ещё не была сохранена, поэтому слои пусты."
        }
        "The graphics stopped working and were started again. The artwork is back as it was last saved, {0}; changes made after that couldn't be kept." => {
            "Графическая система перезапущена после сбоя. Восстановлена версия работы на момент сохранения ({0}). Более поздние изменения потеряны."
        }
        "The graphics stopped working and were started again. The artwork is back as it was last saved; changes made after that couldn't be kept." => {
            "Графическая система перезапущена после сбоя. Восстановлена последняя сохранённая версия работы. Более поздние изменения потеряны."
        }
        "The graphics stopped working before this artwork was first saved, so it couldn't be kept." => {
            "Графическая система остановилась до первого сохранения. Работу сохранить не удалось."
        }
        "The graphics stopped working, and the artwork couldn't be opened again. It is kept as it was last saved: go back to the gallery and open it again." => {
            "После сбоя графики не удалось открыть работу повторно. Вернитесь в галерею и откройте последнюю сохранённую версию."
        }
        "The graphics stopped working, so the latest changes couldn't be saved. The artwork is kept as it was last saved, {0}." => {
            "Из-за сбоя графики последние изменения не сохранились. Доступна версия на момент сохранения ({0})."
        }
        "The graphics stopped working, so the latest changes couldn't be saved. The artwork is kept as it was last saved." => {
            "Из-за сбоя графики последние изменения не сохранились. Доступна последняя сохранённая версия работы."
        }
        "The graphics stopped working. Go back to the gallery and open the artwork again: it comes back as last saved." => {
            "Произошёл сбой графики. Вернитесь в галерею и снова откройте работу. Загрузится последняя сохранённая версия."
        }
        "The interface font is Inter, by The Inter Project Authors, under the SIL Open Font License 1.1." => {
            "В интерфейсе используется шрифт Inter от The Inter Project Authors по лицензии SIL Open Font License 1.1."
        }
        "The interface font is Inter, by The Inter Project Authors.\n\n" => {
            "В интерфейсе используется шрифт Inter от The Inter Project Authors.\n\n"
        }
        "the interface's pipelines: {0} GPU errors, lost {1}" => "конвейеры интерфейса: ошибок GPU {0}, потеряно {1}",
        "The interface's size, colour and notices, its sliders, the area round the canvas and coloured brush previews, each with a switch of its own." => {
            "Размер, цвет и уведомления интерфейса, внешний вид ползунков, область вокруг холста и цветные эскизы кистей — каждая функция включается отдельно."
        }
        "the last export is still ending" => "последний экспорт все еще заканчивается",
        "The last export is still stopping. Try again in a moment." => {
            "Предыдущий экспорт ещё останавливается. Повторите попытку через несколько секунд."
        }
        "The layers couldn't be exported." => "Не удалось экспортировать слои.",
        "the layers couldn't be written" => "слои не могут быть записаны",
        "The library couldn't be copied." => "Не удалось скопировать библиотеку.",
        "The library couldn't be deleted." => "Не удалось удалить библиотеку.",
        "The library couldn't be put back." => "Не удалось восстановить библиотеку.",
        "The library couldn't be renamed." => "Не удалось переименовать библиотеку.",
        "the log" => "журнал",
        "The log couldn't be made ready to share." => "Не удалось подготовить журнал для отправки.",
        "The model couldn't be exported." => "Не удалось экспортировать модель.",
        "the model is not shown yet" => "модель ещё не показана",
        "The modify button □, as long as it is held" => "Пока зажата кнопка модификатора □",
        "the new graphics device was lost too" => "потеряна связь и с новым графическим устройством",
        "The palette couldn't be exported." => "Не удалось экспортировать палитру.",
        "The palettes couldn't be kept." => "Не удалось сохранить палитры.",
        "the PDF is finished" => "PDF готов",
        "The pen is set to erase" => "Перо настроено на стирание",
        "The pen is set to smudge" => "Перо настроено на растушёвку",
        "the picture can't be read" => "изображение не может быть прочитано",
        "The picture couldn't be exported." => "Не удалось экспортировать изображение.",
        "The pictures laid round the canvas show, on the screen alone." => {
            "Картинки, разложенные вокруг холста, видны, только на экране."
        }
        "The plugin couldn't make this artwork." => "Плагину не удалось создать эту работу.",
        "The plugin list isn't here yet." => "Список плагинов ещё не получен.",
        "The plugins couldn't be updated." => "Не удалось обновить плагины.",
        "The plugins' order couldn't be saved." => "Не удалось сохранить порядок плагинов.",
        "The server answered {0}." => "Сервер ответил: {0}.",
        "The stacks' artworks go with them, {0} artworks in all. {1}" => {
            "Выбранные стеки содержат {0} работ, которые также будут удалены. {1}"
        }
        "The stacks' artworks go with them, 1 artwork in all. {0}" => {
            "Выбранные стеки содержат одно изображение, которое также будет удалено. {0}"
        }
        "The system clipboard didn't take the text." => "Системный буфер обмена не принял текст.",
        "The tablet took that three-finger touch: turn off its three-finger screenshot to use three fingers here." => {
            "Планшет перехватил жест. Отключите снимок экрана тремя пальцами в его настройках, чтобы использовать жест здесь."
        }
        "The time-lapse can't be read on this device" => "На этом устройстве таймлапс не читается",
        "The time-lapse can't be read on this device." => "На этом устройстве таймлапс не читается.",
        "The time-lapse couldn't be kept. The disk may be full: replay and export leave out what wasn't kept." => {
            "Не удалось сохранить таймлапс. Возможно, диск заполнен. Несохранённая часть не попадёт в просмотр и экспорт."
        }
        "The time-lapse video couldn't be made." => "Не удалось создать видео таймлапса.",
        "The transform was cancelled because its off-canvas paint could not be kept." => {
            "Трансформация была отменена, потому что её краска на холсте не могла быть сохранена."
        }
        "the window's surface couldn't be set up" => "не удалось настроить поверхность окна",
        "the window's surface: {0}" => "поверхность окна: {0}",
        "Their {0} artworks go with them. {1}" => "Все {0} работы внутри выбранных стеков также будут удалены. {1}",
        "Their 1 artwork goes with them. {0}" => {
            "Художественные работы внутри выбранных стеков также будут удалены. {0}"
        }
        "there are no frames" => "нет кадров",
        "There is no time-lapse to export yet." => "Пока нет таймлапса для экспорта.",
        "There isn't enough graphics memory to smudge on this canvas." => {
            "Для растушёвки на таком холсте не хватает видеопамяти."
        }
        "There isn't enough room on this device to import this file." => {
            "На устройстве не хватает места для импорта этого файла."
        }
        "There's no GPU device to draw it with." => "Нет графического устройства для отрисовки.",
        "There's no picture to paste." => "Нет изображения для вставки.",
        "This artwork can't be exported." => "Эту работу нельзя экспортировать.",
        "This artwork can't be opened." => "Эту работу нельзя открыть.",
        "This artwork couldn't be kept in the gallery." => "Не удалось сохранить работу в галерее.",
        "This artwork couldn't be saved" => "Не удалось сохранить работу",
        "This artwork couldn't be saved." => "Не удалось сохранить работу.",
        "This brush couldn't be shared." => "Не удалось поделиться кистью.",
        "This brush set couldn't be shared." => "Не удалось поделиться набором кистей.",
        "This canvas holds at most {0} layers." => "Предел слоёв для этого холста: {0}.",
        "This device's graphics can't draw the canvas." => "Графическая система устройства не может отрисовать холст.",
        "This file can't be opened." => "Этот файл нельзя открыть.",
        "This file can't be read." => "Этот файл нельзя прочитать.",
        "This file couldn't be read." => "Не удалось прочитать файл.",
        "This file has more layers than a canvas its size can hold ({0})." => {
            "В файле больше слоёв, чем вмещает холст такого размера ({0})."
        }
        "This file has no brushes in it." => "В файле нет кистей.",
        "This file is a different plugin than the list says." => "В этом файле не тот плагин, что указан в списке.",
        "This file is too big for {0} on this device." => "Файл слишком велик для {0} на этом устройстве.",
        "This file isn't a color profile." => "Этот файл не является цветовым профилем.",
        "This file isn't a colour profile that can be used." => "Цветовой профиль из этого файла не поддерживается.",
        "this file isn't one" => "этот файл не является файлом",
        "This file's canvas is larger than this device can hold." => "Устройство не поддерживает холст такого размера.",
        "This fill is too big for a plugin: it stays as it is." => {
            "Область заливки слишком велика для плагина. Заливка не изменится."
        }
        "This filter takes too long on a canvas this big." => "Фильтр слишком долго обрабатывает холст такого размера.",
        "This filter's code can't run in ProCraft." => "Код фильтра не запускается в ProCraft.",
        "This filter's files don't hold up." => "Файлы фильтра повреждены.",
        "This folder couldn't be used." => "Не удалось использовать папку.",
        "this font can't be read" => "этот шрифт не может быть прочитан",
        "This is ProCraft's 32-bit version, for older tablets. This tablet runs the 64-bit one, which newer Android expects: install the file ending in arm64.apk over this one, and your artworks stay." => {
            "Это 32-разрядная версия ProCraft для старых планшетов. На вашем планшете работает 64-разрядная версия для новых выпусков Android. Установите файл с окончанием arm64.apk поверх текущей версии, чтобы сохранить свои работы."
        }
        "This isn't a ProCraft plugin." => "Этот файл не является плагином ProCraft.",
        "This kind of PSD can't be opened." => "Этот тип PSD не поддерживается.",
        "This kind of PSD isn't read (bitmap, indexed, Lab or 32 bits a channel)." => {
            "Этот тип PSD не поддерживается (битовый, индексированный, Lab или 32 бита на канал)."
        }
        "This layer is empty" => "Слой пуст",
        "This library can't be opened." => "Эту библиотеку нельзя открыть.",
        "This library couldn't be added." => "Не удалось добавить библиотеку.",
        "This library couldn't be shared." => "Не удалось поделиться библиотекой.",
        "This library has no brushes to share." => "В библиотеке нет кистей для отправки.",
        "This model can't be opened: {0}." => "Не удалось открыть модель: {0}.",
        "This model can't be opened." => "Эту модель нельзя открыть.",
        "This model couldn't be read." => "Не удалось прочитать модель.",
        "This pack is too big for {0} on this device." => "Пакет слишком велик для {0} на этом устройстве.",
        "This palette can't be read." => "Не удалось прочитать палитру.",
        "This panel needs a web view" => "Эта панель нуждается в веб-представлении",
        "This PDF can't be opened." => "Не удалось открыть PDF.",
        "This PDF has more pages than a canvas its size can hold as layers ({0})." => {
            "Страниц в PDF больше, чем слоёв вмещает холст такого размера ({0})."
        }
        "this photo has no colours" => "на этой фотографии нет цветов",
        "this picture can't be opened" => "эту картинку нельзя открыть",
        "This picture can't be opened" => "Эта картинка не может быть открыта",
        "this picture can't be read" => "это изображение не может быть прочитано",
        "This picture couldn't be kept in the gallery." => "Не удалось сохранить изображение в галерее.",
        "This picture couldn't be used." => "Не удалось использовать изображение.",
        "This picture couldn't be used. Pick a PNG or a JPEG." => {
            "Не удалось использовать изображение. Выберите PNG или JPEG."
        }
        "This plugin adds a filter to Adjustments, which changes only the layer you use it on." => {
            "Плагин добавляет фильтр в список коррекций. Он действует только на слой, к которому вы его примените."
        }
        "This plugin adds filters to Adjustments, which change only the layer you use them on." => {
            "Плагин добавляет фильтры в список коррекций. Они действуют только на слой, к которому вы их примените."
        }
        "This plugin asks for permissions ProCraft doesn't give." => {
            "Плагин запрашивает разрешения, которые ProCraft не выдаёт."
        }
        "This plugin can act on your artwork each time you add a layer." => {
            "Плагин может менять работу при каждом добавлении слоя."
        }
        "This plugin can act on your artwork each time you finish a stroke." => {
            "Плагин может менять работу при завершении каждого штриха."
        }
        "This plugin can add kinds of layer whose strokes it keeps, and draw them again." => {
            "Плагин может добавлять типы слоёв, на которых сохраняет и заново отрисовывает отдельные штрихи."
        }
        "This plugin can bring artworks from a folder you pick into your gallery." => {
            "Плагин может переносить работы из выбранной папки в галерею."
        }
        "This plugin can change how hard your strokes press, a finger's too." => {
            "Плагин может менять нажим штриха, в том числе при рисовании пальцем."
        }
        "This plugin can change how many parts radial symmetry makes." => {
            "Плагин может менять число секторов радиальной симметрии."
        }
        "This plugin can change how the canvas looks on the screen, never the artwork." => {
            "Плагин может менять отображение холста на экране. Сама работа не меняется."
        }
        "This plugin can change how the colour panel's Classic picker looks." => {
            "Плагин может менять вид средства выбора цвета на вкладке \"Классика\"."
        }
        "This plugin can change how the colour panel's sliders and swatch work." => {
            "Плагин может менять работу ползунков и образца цвета на панели цвета."
        }
        "This plugin can change how the side bar's sliders look." => {
            "Плагин может менять вид ползунков боковой панели."
        }
        "This plugin can change the interface's colours." => "Плагин может менять цвета интерфейса.",
        "This plugin can change the opacity of all the layers you've picked at once." => {
            "Плагин может менять непрозрачность всех выбранных слоёв одновременно."
        }
        "This plugin can change what your keyboard's keys do." => "Плагин может менять назначение клавиш клавиатуры.",
        "This plugin can change where your strokes land." => "Плагин может смещать положение штрихов.",
        "This plugin can dim the layers but the one you're on, on the screen alone." => {
            "Плагин может приглушать на экране все слои, кроме текущего."
        }
        "This plugin can do anything ProCraft can do, including reading and changing your artworks and reading and writing its own files, and it can use the internet once you let it. Only turn it on if you trust who made it." => {
            "Этот плагин может делать все, что может ProCraft, включая чтение и изменение ваших рисунков и чтение и запись своих собственных файлов, и он может использовать интернет, как только вы позволите ему. Включите его только, если вы доверяете создателю."
        }
        "This plugin can draw frames between your animation's frames." => {
            "Плагин может рисовать промежуточные кадры для анимации."
        }
        "This plugin can draw the brush library's sample strokes in another colour." => {
            "Плагин может менять цвет образцов штрихов в библиотеке кистей."
        }
        "This plugin can draw the colour panel's Classic picker its own way." => {
            "Плагин может сам отрисовывать средство выбора цвета на вкладке \"Классика\"."
        }
        "This plugin can give the canvas a paper that your strokes and its background show." => {
            "Плагин может задать бумагу для холста. Её текстура видна на фоне и влияет на штрихи."
        }
        "This plugin can hide the notice undo and redo show." => {
            "Плагин может скрывать уведомления при отмене и повторе."
        }
        "This plugin can hide the notices shown when something is done." => {
            "Плагин может скрывать уведомления о выполненных действиях."
        }
        "This plugin can keep a copy of each artwork you save in a folder you pick." => {
            "Плагин может сохранять копии работ в выбранную папку."
        }
        "This plugin can keep panels open while you paint." => {
            "Плагин может оставлять панели открытыми во время рисования."
        }
        "This plugin can keep the interface clear of the status bar and the camera." => {
            "Плагин может не допускать перекрытия интерфейса строкой состояния и камерой."
        }
        "This plugin can keep two-finger gestures from turning the canvas." => {
            "Плагин может блокировать поворот холста при жестах двумя пальцами."
        }
        "This plugin can let more than one Reference window be open." => {
            "Плагин может открывать несколько окон референса одновременно."
        }
        "This plugin can let panels float in windows of their own." => {
            "Плагин может делать панели отдельными плавающими окнами."
        }
        "This plugin can make ColorDrop fill by every layer you see." => {
            "Плагин может учитывать контуры всех видимых слоёв при заливке ColorDrop."
        }
        "This plugin can make parts of the interface bigger or smaller." => {
            "Плагин может менять размер отдельных частей интерфейса."
        }
        "This plugin can make QuickShape snap strokes to curves." => {
            "Плагин может преобразовывать штрихи в кривые через QuickShape."
        }
        "This plugin can make the eyedropper read the current layer alone." => {
            "Плагин может ограничить выбор цвета пипеткой текущим слоем."
        }
        "This plugin can make the interface bigger or smaller." => "Плагин может менять размер интерфейса.",
        "This plugin can make your strokes fill what they go round." => {
            "Плагин может заливать область внутри контура штриха."
        }
        "This plugin can play a sound as you draw." => "Плагин может воспроизводить звук во время рисования.",
        "This plugin can put the time-lapse videos you export in a folder you pick." => {
            "Плагин может помещать экспортированные таймлапсы в выбранную папку."
        }
        "This plugin can put what you paste into the current mask." => {
            "Плагин может вставлять содержимое в текущую маску."
        }
        "This plugin can read brush files and draw their brushes its own way." => {
            "Плагин может читать файлы кистей и отрисовывать эти кисти своим способом."
        }
        "This plugin can set a brush's settings at random in the brush studio." => {
            "Плагин может задавать случайные параметры кисти в студии кистей."
        }
        "This plugin can show a colour on the rows of layers it has marked." => {
            "Плагин может показывать цветные метки рядом с помеченными слоями."
        }
        "This plugin can show a picture you pick round the canvas." => {
            "Плагин может показывать выбранное изображение вокруг холста."
        }
        "This plugin can show the canvas smoothed when zoomed in, on the screen alone." => {
            "Плагин может сглаживать изображение при увеличении холста на экране."
        }
        "This plugin can show the floating colour window with its picker alone." => {
            "Плагин может оставить в плавающем окне цвета только средство выбора цвета."
        }
        "This plugin can snap, fold and dock the floating panels." => {
            "Плагин может привязывать, сворачивать и закреплять плавающие панели у краёв."
        }
        "This plugin can take parts out of a ColorDrop fill." => "Плагин может исключать участки из заливки ColorDrop.",
        "This plugin comes with a set of brushes, added to your brush library when you turn it on." => {
            "В комплект плагина входит набор кистей. Он появится в библиотеке кистей при включении плагина."
        }
        "This plugin couldn't be downloaded." => "Не удалось загрузить этот плагин.",
        "This plugin couldn't be installed." => "Не удалось установить этот плагин.",
        "This plugin couldn't be removed." => "Не удалось удалить плагин.",
        "This plugin couldn't be saved." => "Не удалось сохранить плагин.",
        "This plugin describes itself wrongly." => "В описании плагина есть ошибка.",
        "This plugin doesn't come from a place it can be updated from." => {
            "Этот плагин получен не из источника, откуда его можно обновить."
        }
        "This plugin file couldn't be read." => "Не удалось прочитать файл плагина.",
        "This plugin file is damaged." => "Файл плагина повреждён.",
        "This plugin file isn't safe to open." => "Файл плагина небезопасно открывать.",
        "This plugin has no README." => "У этого плагина нет файла README.",
        "This plugin is too big to download." => "Этот плагин слишком велик для загрузки.",
        "This plugin is too big to import." => "Плагин слишком велик для импорта.",
        "This plugin isn't for ProCraft." => "Этот плагин не предназначен для ProCraft.",
        "This plugin isn't on the plugin list." => "Этого плагина нет в списке плагинов.",
        "This plugin isn't one the app comes with." => "Этот плагин не входит в комплект приложения.",
        "This plugin needs a newer ProCraft." => "Плагину нужна более новая версия ProCraft.",
        "This plugin's brushes can't be read." => "Не удалось прочитать кисти плагина.",
        "This plugin's code can't run in ProCraft." => "Код плагина не запускается в ProCraft.",
        "This plugin's files don't match its list." => "Файлы плагина не соответствуют списку.",
        "This release has no plugin file." => "В этом выпуске нет файла плагина.",
        "This sound couldn't be used." => "Не удалось использовать этот звук.",
        "this video can't be opened" => "это видео не может быть открыто",
        "This video can't be opened." => "Не удалось открыть видео.",
        "This works on one layer at a time: choose just one." => {
            "Эта команда работает с одним слоем. Выберите только один."
        }
        "Threshold {0}%" => "Порог {0}%",
        "timed taper" => "Сужение штриха по времени",
        "Titania" => "Titania",
        "Toggle visibility" => "Переключить видимость",
        "Tool Belt" => "Панель инструментов",
        "Tools" => "Инструменты",
        "Torrent" => "Поток",
        "Toscana" => "Toscana",
        "Touch is set to erase" => "Касание настроено на стирание",
        "Touch is set to smudge" => "Касание настроено на растушёвку",
        "Transforming: move it a pixel" => "Трансформация: сдвинуть на пиксель",
        "Transforming: move it down" => "Трансформация: сдвинуть вниз",
        "Transforming: move it left" => "Трансформация: сдвинуть влево",
        "Transforming: move it right" => "Трансформация: сдвинуть вправо",
        "Transforming: move it up" => "Трансформация: сдвинуть вверх",
        "Transparent background" => "Прозрачный фон",
        "Treacle" => "Сироп",
        "Trevose" => "Trevose",
        "Triangle" => "Треугольник",
        "Triangles" => "Треугольники",
        "Trigonum" => "Тригонум",
        "TT" => "Тт",
        "Tundra" => "Тундра",
        "Turn it back a step" => "Повернуть на шаг назад",
        "Turn Liquify with the pen" => "Управлять пластикой вращением пера",
        "Turn Off" => "Выключить",
        "Turn off Restricted mode?" => "Отключить ограниченный режим?",
        "Turn on ibisPaint brushes in Actions › Plugins to use their original settings." => {
            "Включите кисти ibisPaint в разделе Действия › Плагины, чтобы использовать их исходные параметры."
        }
        "Turn the canvas" => "Поворот холста",
        "Turn the canvas (with Shift, in 15° steps)" => "Повернуть холст (с Shift шаг 15°)",
        "Turn the canvas 15° (with Shift, back)" => "Повернуть холст на 15° (с Shift обратно)",
        "Turn the canvas a step" => "Повернуть холст на один шаг",
        "Turn Them Off" => "Отключить плагины",
        "Turnstone" => "Поворотный камень",
        "turntable {0}" => "вращение модели {0}",
        "Turpentine" => "Скипидар",
        "Twig" => "Ветка",
        "Twigs" => "Веточки",
        "Twisted Tree" => "Скрученное дерево",
        "Type of Symmetry" => "Тип симметрии",
        "Typeface" => "Гарнитура",
        "Ultrafine Nozzle" => "Ультратонкое сопло",
        "Underhill" => "Underhill",
        "Undo {0}" => "Отменить: {0}",
        "Undo and redo go by without the notice naming what they did." => {
            "Отмена и повторение проходят без уведомления о том, что они сделали."
        }
        "Undo Toggle visibility" => "Отменено: изменение видимости",
        "ungroup" => "разгруппировать",
        "Ungroup" => "Разгруппировать",
        "uniform transform" => "пропорциональная трансформация",
        "unlock layer" => "разблокировать слой",
        "Unlock layer" => "Разблокировать слой",
        "unlock Layer Group" => "разблокировать группу слоёв",
        "Unlock Layer Group" => "Разблокировать группу слоёв",
        "Untitled" => "Без названия",
        "Untitled Palette" => "Палитра без названия",
        "Update" => "Обновить",
        "Update all" => "Обновить все",
        "Updated {0}" => "Обновлён {0}",
        "Updating…" => "Обновление…",
        "Uppercase" => "Верхний регистр",
        "USDZ" => "USDZ",
        "Valencia" => "Valencia",
        "Values only, more Reference windows and Reset rotation, each with a switch of its own. What you save and export stays as it is." => {
            "Просмотр значений, дополнительные окна референсов и сброс поворота — каждая функция включается отдельно. При сохранении и экспорте изображение не меняется."
        }
        "Veins" => "Вены",
        "Venetian" => "Венецианская",
        "Verbena" => "Вербена",
        "Version {0}" => "Версия {0}",
        "Version {0}\nPublisher: {1} (not checked)\n{2}" => "Версия {0}\nИздатель: {1} (не проверен)\n{2}",
        "Version {0} (installed: {1})" => "Версия {0} (установлена: {1})",
        "Version {0} Build {1}" => "Версия {0}, сборка {1}",
        "Victoria Street" => "Victoria Street",
        "Victorian" => "Викторианская",
        "View" => "Вид",
        "View tools" => "Инструменты просмотра",
        "Violet" => "Сине-фиолетовый",
        "Volcanic Ash" => "Вулканический пепел",
        "waiting for the canvas" => "ожидание холста",
        "Wallaby" => "Валлаби",
        "Warbler" => "Пеночка",
        "warp transform" => "деформация по сетке",
        "Wasteland" => "Пустошь",
        "Water Bleed" => "Расплыв по воде",
        "Water Drip" => "Капля воды",
        "Water Drops" => "Капли воды",
        "Water Flicks" => "Брызги воды",
        "Water Pen" => "Водяное перо",
        "Watercolor" => "Акварель",
        "Watercress" => "Водяной кресс",
        "Wavecrest" => "Гребень волны",
        "Waveform" => "Волновая форма",
        "Wet Acrylic" => "Мокрая акриловая",
        "Wet Glaze" => "Мокрая глазурь",
        "Wet Sponge" => "Мокрая губка",
        "Wexcombe" => "Wexcombe",
        "What came back can't be read." => "Полученный ответ не читается.",
        "What it can do" => "Что он умеет",
        "What's new" => "Что нового",
        "Wheatgrass" => "Пшеничная трава",
        "White" => "Белый",
        "White Lilac" => "Белая сирень",
        "Whitsand Bay" => "Whitsand Bay",
        "Wide Color" => "Широкий цветовой охват",
        "Window" => "Окно",
        "Wombat" => "Вонбат",
        "Wood" => "Дерево",
        "Wood Grain" => "Волокна дерева",
        "Woodsman" => "Лесник",
        "writing a layer" => "запись слоя",
        "writing a layer's plugin data" => "запись данных плагина для слоя",
        "writing a layer's store" => "запись данных слоя",
        "writing a reference picture" => "запись изображения референса",
        "writing off-canvas paint" => "письмо off-холст краски",
        "writing the artwork" => "запись работы",
        "writing the brush file" => "запись файла кисти",
        "writing the log to share" => "запись журнала для совместного использования",
        "writing the plugin's artwork" => "запись работы плагина",
        "writing the reference picture" => "запись изображения референса",
        "writing undo history" => "запись истории отмены",
        "Wyvern Heath" => "Wyvern Heath",
        "Yarra" => "Yarra",
        "Yarrow" => "Тысячелистник",
        "Yellow Green" => "Жёлто-зелёный",
        "Yellow Orange" => "Жёлто-оранжевый",
        "You can't undo this." => "Ты не можешь отменить это.",
        "Your device ran low on memory. Closing other apps first may help." => {
            "На устройстве не хватает памяти. Попробуйте сначала закрыть другие приложения."
        }
        "Zombie Skin" => "Кожа зомби",
        "Zoom distance" => "Дистанция масштабирования",
        "Zoom in" => "Увеличить",
        "Zoom in or out" => "Изменить масштаб",
        "Zoom out" => "Уменьшить",
        "Zzzap" => "Зззап",
    };
    if translated != source {
        Cow::Borrowed(translated)
    } else {
        let upstream = procraft_core::tr(source);
        if upstream != source { Cow::Borrowed(upstream) } else { translate_dynamic(source, app_language) }
    }
}

/// Short labels for the six narrow tabs in the Actions panel.
/// These are deliberately shorter than the full translations so they fit without touching.
pub fn tab_label<'a>(source: &'a str) -> Cow<'a, str> {
    tab_label_for_language(source, procraft_core::app_language())
}

fn tab_label_for_language<'a>(source: &'a str, app_language: &str) -> Cow<'a, str> {
    if let Some(translated) = crate::language_packs::translate_override(source) {
        return translated;
    }
    if app_language != "ru" {
        return Cow::Borrowed(procraft_core::tr(source));
    }
    match source {
        "Add" => Cow::Borrowed("Добавить"),
        "Canvas" => Cow::Borrowed("Холст"),
        "Share" => Cow::Borrowed("Экспорт"),
        "Video" => Cow::Borrowed("Видео"),
        "Prefs" => Cow::Borrowed("Настр."),
        "Help" => Cow::Borrowed("Справка"),
        _ => translate_for_language(source, app_language),
    }
}

fn translate_dynamic<'a>(source: &'a str, app_language: &str) -> Cow<'a, str> {
    if let Some(rest) = source.strip_prefix("Share ") {
        return Cow::Owned(format!("Поделиться {}", translate_for_language(rest, app_language).as_ref()));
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
    use super::{tab_label_for_language, translate_for_language};
    use std::borrow::Cow;

    // Test the Russian overlay with an explicit language argument. Do not mutate the
    // process-wide core locale: Rust runs unit tests in parallel.
    fn translate(source: &str) -> Cow<'_, str> {
        translate_for_language(source, "ru")
    }

    fn tab_label(source: &str) -> Cow<'_, str> {
        tab_label_for_language(source, "ru")
    }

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
        assert_eq!(tab_label("Share"), "Экспорт");
        assert_eq!(tab_label("Prefs"), "Настр.");
        assert_eq!(tab_label("Help"), "Справка");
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
