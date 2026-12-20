//! The Linux microphone note shown when ALSA's default device goes to a
//! sound card directly instead of the sound server (#3970).
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

const NOTE: &str = "keybolo is recording from another sound card, not this microphone. Install pipewire-alsa, then restart keybolo.";

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    (NOTE, [
        "keybolo nagrywa z innej karty dźwiękowej, a nie z tego mikrofonu. Zainstaluj pipewire-alsa, a potem uruchom keybolo ponownie.",
        "keybolo 正在从另一块声卡录音，而不是这个麦克风。请安装 pipewire-alsa，然后重新启动 keybolo。",
        "keybolo はこのマイクではなく、別のサウンドカードから録音しています。pipewire-alsa をインストールしてから keybolo を再起動してください。",
        "keybolo nimmt von einer anderen Soundkarte auf, nicht von diesem Mikrofon. Installiere pipewire-alsa und starte keybolo dann neu.",
        "keybolo está grabando desde otra tarjeta de sonido, no desde este micrófono. Instala pipewire-alsa y luego reinicia keybolo.",
        "keybolo записує з іншої звукової карти, а не з цього мікрофона. Установіть pipewire-alsa, а потім перезапустіть keybolo.",
    ]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[(
    NOTE,
    "keybolo enregistre depuis une autre carte son, pas depuis ce micro. Installez pipewire-alsa, puis redémarrez keybolo.",
)];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[(
    NOTE,
    "O keybolo está gravando de outra placa de som, não deste microfone. Instale o pipewire-alsa e reinicie o keybolo.",
)];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[(
    NOTE,
    "keybolo записывает с другой звуковой карты, а не с этого микрофона. Установите pipewire-alsa и перезапустите keybolo.",
)];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[(
    NOTE,
    "A keybolo egy másik hangkártyáról rögzít, nem erről a mikrofonról. Telepítsd a pipewire-alsa csomagot, majd indítsd újra a keyboloet.",
)];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[(
    NOTE,
    "keybolo bu mikrofondan değil, başka bir ses kartından kaydediyor. pipewire-alsa paketini kurun, ardından keybolo'i yeniden başlatın.",
)];
