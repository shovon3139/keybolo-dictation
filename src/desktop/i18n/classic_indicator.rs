//! Labs › Classic indicator strings: the Labs card title and summary.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Classic indicator", ["Klasyczny wskaźnik", "经典指示器", "クラシックインジケータ", "Klassische Anzeige", "Indicador clásico", "Класичний індикатор"]),
    ("Show keybolo's classic slim red recording bar instead of the dot indicator", ["Pokazuj klasyczny wąski czerwony pasek nagrywania keybolo zamiast wskaźnika kropkowego", "显示 keybolo 经典的细长红色录音条，而不是点阵指示器", "ドットインジケータの代わりに keybolo のクラシックな細い赤い録音バーを表示します", "Zeige den klassischen schmalen roten Aufnahmebalken von keybolo statt der Punktanzeige", "Muestra la clásica barra roja delgada de grabación de keybolo en lugar del indicador de puntos", "Показувати класичну вузьку червону смужку запису keybolo замість точкового індикатора"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Classic indicator", "Indicateur classique"),
    (
        "Show keybolo's classic slim red recording bar instead of the dot indicator",
        "Affichez la fine barre rouge d'enregistrement classique de keybolo au lieu de l'indicateur à points",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Classic indicator", "Indicador clássico"),
    (
        "Show keybolo's classic slim red recording bar instead of the dot indicator",
        "Mostre a clássica barra vermelha fina de gravação do keybolo em vez do indicador de pontos",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Classic indicator", "Классический индикатор"),
    (
        "Show keybolo's classic slim red recording bar instead of the dot indicator",
        "Показывать классическую узкую красную полоску записи keybolo вместо точечного индикатора",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Classic indicator", "Klasszikus jelző"),
    (
        "Show keybolo's classic slim red recording bar instead of the dot indicator",
        "A pontjelző helyett a keybolo klasszikus keskeny piros felvételi sávját jeleníti meg",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Classic indicator", "Klasik gösterge"),
    (
        "Show keybolo's classic slim red recording bar instead of the dot indicator",
        "Nokta göstergesi yerine keybolo'in klasik ince kırmızı kayıt çubuğunu gösterin",
    ),
];
