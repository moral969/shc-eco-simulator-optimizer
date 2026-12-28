//! English is the source language, so this table only maps texts that are written in
//! Russian in the sources (legacy hints in main.slint and the core's optimizer log).

pub(super) const PHRASES: &[(&str, &str)] = &[
    (
        "Итераций отжига на каждый поток. Больше — дольше, но результат лучше.",
        "Annealing iterations per thread. More takes longer, but the result is better.",
    ),
    (
        "Число параллельных потоков поиска. Обычно число ядер минус один.",
        "Number of parallel search threads. Usually the number of cores minus one.",
    ),
    (
        "Макс. число мастерских со стеной-трюком в решении (длина стены любая). 0 — стены не используются.",
        "Max. number of workshop rows built with a trick wall in a solution (any wall length). 0 - no walls are used.",
    ),
    (
        "Вокруг склада (и по диагонали) остаётся свободная клетка: здания и стены вплотную к складу не ставятся. Снимите галочку, чтобы отключить.",
        "A free cell is kept around a stockpile (diagonals included): buildings and walls are not placed right next to it. Uncheck to disable.",
    ),
    (
        "Соприкасающиеся здания исходной карты — неделимые группы: двигаются и вращаются только целиком. Выключено — здания двигаются по одному.",
        "Touching buildings of the source map are indivisible groups: they move and rotate only as a whole. Off - buildings move one by one.",
    ),
    (
        "Макс. число зданий в кластере из слипшихся исходных групп. 0 — без ограничения. Не мешает двигать большую группу целиком.",
        "Max. number of buildings in a cluster of merged source groups. 0 - unlimited. Does not prevent moving a large group as a whole.",
    ),
    (
        "Anchor: зафиксировать здание — оптимизатор его не двигает. Выберите режим и кликайте по зданиям на карте, ПКМ — выход.",
        "Anchor: pin a building so the optimizer does not move it. Pick the mode and click buildings on the map, right click to exit.",
    ),
    (
        "Варианты появятся здесь во время оптимизации (до 3)",
        "Variants will appear here during optimization (up to 3)",
    ),
];

/// Words of the core's optimizer log (the core itself is not changed).
pub(super) const WORDS: &[(&str, &str)] = &[
    ("ОШИБКА", "ERROR"),
    ("нет оружейной", "no Armoury"),
    ("нет ни одной мастерской", "no workshops"),
    (
        "все здания заякорены — двигать нечего",
        "all buildings are anchored, nothing to move",
    ),
    ("не назначен склад ресурса", "no stockpile assigned for"),
    ("Старт", "Start"),
    ("потоков", "threads"),
    ("итераций", "iterations"),
    ("подвижных зданий", "movable buildings"),
    ("попыток стены", "wall attempts"),
    ("Групп", "Groups"),
    ("многозвенных", "multi-building"),
    ("лимит кластера", "cluster limit"),
    ("зазор у складов", "stock gap"),
    ("вкл", "on"),
    ("выкл", "off"),
    ("нет", "none"),
    ("новый рекорд", "new record"),
    ("поток", "thread"),
    ("ошибка сохранения", "save error"),
];
