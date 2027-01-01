//! TinyASR's files at one pinned revision. Hexium offers them as one model:
//! a pack is only how the weights are published, and `Auto` picks it.

use std::borrow::Cow;

use crate::transcription::models::{AUTO_LANGUAGE, GgufArtifact};
use crate::transcription::spoken_languages;

/// One recognizer file and the languages Hexium reads with it: Hex's code,
/// then the pack's own. A language two packs share is listed under the one
/// trained for fewer languages, or for Persian and Bangla the one of its own.
pub(super) struct Pack {
    pub file: GgufArtifact,
    pub languages: &'static [(&'static str, &'static str)],
}

const fn artifact(
    filename: &'static str,
    local: &'static str,
    bytes: u64,
    sha256: &'static str,
) -> GgufArtifact {
    GgufArtifact {
        filename: Cow::Borrowed(filename),
        stored_as: Some(local),
        repository: "TelegramMessenger/TinyASR",
        revision: "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239",
        bytes,
        sha256: Cow::Borrowed(sha256),
        architecture: "tinyasr",
        variant: Cow::Borrowed(local),
    }
}

/// Silero, which finds the speech for the recognizers and TinyLID.
pub(in crate::transcription) static VAD: GgufArtifact = artifact(
    "models/silero_vad.onnx.gz",
    "tinyasr-silero.onnx.gz",
    1_936_861,
    "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
);
/// TinyLID, which names the language for `Auto`.
pub(super) static LID: GgufArtifact = artifact(
    "models/tinylid.bin.gz",
    "tinyasr-tinylid.bin.gz",
    3_877_996,
    "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
);

#[rustfmt::skip]
pub(super) static PACKS: &[Pack] = &[
    Pack {
        file: artifact("models/en-es-it-pt.tzf.gz", "tinyasr-en-es-it-pt.tzf.gz", 32_201_841, "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20"),
        languages: &[("en", "en"), ("es", "es"), ("it", "it"), ("pt", "pt")],
    },
    Pack {
        file: artifact("models/ta-te-kn-ml.tzf.gz", "tinyasr-ta-te-kn-ml.tzf.gz", 38_749_394, "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853"),
        languages: &[("ta", "ta"), ("te", "te"), ("kn", "kn"), ("ml", "ml")],
    },
    Pack {
        file: artifact("models/hi-mr-ur.tzf.gz", "tinyasr-hi-mr-ur.tzf.gz", 31_845_582, "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed"),
        languages: &[("hi", "hi"), ("mr", "mr"), ("ur", "ur")],
    },
    Pack {
        file: artifact("models/bn.tzf.gz", "tinyasr-bn.tzf.gz", 35_834_382, "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791"),
        languages: &[("bn", "bn")],
    },
    Pack {
        file: artifact("models/gu-bn-pa-si-or-as.tzf.gz", "tinyasr-gu-bn-pa-si-or-as.tzf.gz", 38_290_793, "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d"),
        languages: &[("gu", "gu"), ("pa", "pa"), ("si", "si"), ("or", "or"), ("as", "as")],
    },
    Pack {
        file: artifact("models/ar.tzf.gz", "tinyasr-ar.tzf.gz", 31_288_180, "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3"),
        languages: &[("ar", "ar")],
    },
    Pack {
        file: artifact("models/fa.tzf.gz", "tinyasr-fa.tzf.gz", 35_815_690, "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f"),
        languages: &[("fa", "fa")],
    },
    Pack {
        file: artifact("models/he.tzf.gz", "tinyasr-he.tzf.gz", 37_799_563, "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365"),
        languages: &[("he", "he")],
    },
    Pack {
        file: artifact("models/ku.tzf.gz", "tinyasr-ku.tzf.gz", 36_787_158, "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8"),
        languages: &[("ku", "ku-Kurmanji"), ("ckb", "ku-Sorani")],
    },
    Pack {
        file: artifact("models/tr-az.tzf.gz", "tinyasr-tr-az.tzf.gz", 31_313_496, "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78"),
        languages: &[("tr", "tr"), ("az", "az")],
    },
    Pack {
        file: artifact("models/kk-ky.tzf.gz", "tinyasr-kk-ky.tzf.gz", 37_766_858, "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12"),
        languages: &[("kk", "kk"), ("ky", "ky")],
    },
    Pack {
        file: artifact("models/uz.tzf.gz", "tinyasr-uz.tzf.gz", 34_192_838, "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546"),
        languages: &[("uz", "uz-Latn")],
    },
    Pack {
        file: artifact("models/tk.tzf.gz", "tinyasr-tk.tzf.gz", 36_778_359, "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967"),
        languages: &[("tk", "tk")],
    },
    Pack {
        file: artifact("models/tg.tzf.gz", "tinyasr-tg.tzf.gz", 36_742_394, "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69"),
        languages: &[("tg", "tg")],
    },
    Pack {
        file: artifact("models/tt-ba.tzf.gz", "tinyasr-tt-ba.tzf.gz", 37_754_681, "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052"),
        languages: &[("tt", "tt"), ("ba", "ba")],
    },
    Pack {
        file: artifact("models/mn.tzf.gz", "tinyasr-mn.tzf.gz", 36_715_471, "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295"),
        languages: &[("mn", "mn")],
    },
    Pack {
        file: artifact("models/ka-hy.tzf.gz", "tinyasr-ka-hy.tzf.gz", 36_813_389, "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b"),
        languages: &[("ka", "ka"), ("hy", "hy")],
    },
    Pack {
        file: artifact("models/zh.tzf.gz", "tinyasr-zh.tzf.gz", 37_248_428, "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59"),
        languages: &[("zh", "zh-Hans")],
    },
    Pack {
        file: artifact("models/yue.tzf.gz", "tinyasr-yue.tzf.gz", 39_728_127, "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e"),
        languages: &[("yue", "yue")],
    },
    Pack {
        file: artifact("models/ja.tzf.gz", "tinyasr-ja.tzf.gz", 38_764_152, "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7"),
        languages: &[("ja", "ja")],
    },
    Pack {
        file: artifact("models/ko.tzf.gz", "tinyasr-ko.tzf.gz", 37_771_646, "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0"),
        languages: &[("ko", "ko")],
    },
    Pack {
        file: artifact("models/vi.tzf.gz", "tinyasr-vi.tzf.gz", 36_794_068, "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe"),
        languages: &[("vi", "vi")],
    },
    Pack {
        file: artifact("models/th-lo.tzf.gz", "tinyasr-th-lo.tzf.gz", 36_804_870, "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8"),
        languages: &[("th", "th"), ("lo", "lo")],
    },
    Pack {
        file: artifact("models/en-km.tzf.gz", "tinyasr-en-km.tzf.gz", 30_127_841, "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590"),
        languages: &[("km", "km")],
    },
    Pack {
        file: artifact("models/my.tzf.gz", "tinyasr-my.tzf.gz", 35_838_550, "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce"),
        languages: &[("my", "my")],
    },
    Pack {
        file: artifact("models/id-ms.tzf.gz", "tinyasr-id-ms.tzf.gz", 31_307_736, "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac"),
        languages: &[("id", "id"), ("ms", "ms")],
    },
    Pack {
        file: artifact("models/fr-de.tzf.gz", "tinyasr-fr-de.tzf.gz", 32_274_593, "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226"),
        languages: &[("fr", "fr"), ("de", "de")],
    },
    Pack {
        file: artifact("models/nl-sv-no-da-is-af.tzf.gz", "tinyasr-nl-sv-no-da-is-af.tzf.gz", 38_278_216, "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234"),
        languages: &[("nl", "nl"), ("sv", "sv"), ("no", "no-Bokmål"), ("nn", "no-Nynorsk"), ("da", "da"), ("is", "is"), ("af", "af")],
    },
    Pack {
        file: artifact("models/en-ru-uk.tzf.gz", "tinyasr-en-ru-uk.tzf.gz", 33_400_935, "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53"),
        languages: &[("ru", "ru"), ("uk", "uk")],
    },
    Pack {
        file: artifact("models/be.tzf.gz", "tinyasr-be.tzf.gz", 36_771_925, "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744"),
        languages: &[("be", "be")],
    },
    Pack {
        file: artifact("models/pl-cs-sk.tzf.gz", "tinyasr-pl-cs-sk.tzf.gz", 31_813_763, "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd"),
        languages: &[("pl", "pl"), ("cs", "cs"), ("sk", "sk")],
    },
    Pack {
        file: artifact("models/hu-fi-et.tzf.gz", "tinyasr-hu-fi-et.tzf.gz", 37_774_766, "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353"),
        languages: &[("hu", "hu"), ("fi", "fi"), ("et", "et")],
    },
    Pack {
        file: artifact("models/lt-lv.tzf.gz", "tinyasr-lt-lv.tzf.gz", 36_807_639, "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991"),
        languages: &[("lt", "lt"), ("lv", "lv")],
    },
    Pack {
        file: artifact("models/ro-sq.tzf.gz", "tinyasr-ro-sq.tzf.gz", 36_809_390, "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91"),
        languages: &[("ro", "ro"), ("sq", "sq")],
    },
    Pack {
        file: artifact("models/bg-sr-hr-bs-sl-mk.tzf.gz", "tinyasr-bg-sr-hr-bs-sl-mk.tzf.gz", 36_792_910, "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189"),
        languages: &[("bg", "bg"), ("sr", "sr"), ("hr", "hr"), ("bs", "bs"), ("sl", "sl"), ("mk", "mk")],
    },
    Pack {
        file: artifact("models/el.tzf.gz", "tinyasr-el.tzf.gz", 35_845_004, "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361"),
        languages: &[("el", "el")],
    },
    Pack {
        file: artifact("models/am.tzf.gz", "tinyasr-am.tzf.gz", 36_730_123, "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827"),
        languages: &[("am", "am")],
    },
];

/// Every language of [`PACKS`], in its order (`the_catalog_names_every_language_once`).
#[rustfmt::skip]
pub(super) const LANGUAGES: &[&str] = &[
    "en", "es", "it", "pt", "ta", "te", "kn", "ml", "hi", "mr", "ur", "bn", "gu", "pa",
    "si", "or", "as", "ar", "fa", "he", "ku", "ckb", "tr", "az", "kk", "ky", "uz", "tk",
    "tg", "tt", "ba", "mn", "ka", "hy", "zh", "yue", "ja", "ko", "vi", "th", "lo", "km",
    "my", "id", "ms", "fr", "de", "nl", "sv", "no", "nn", "da", "is", "af", "ru", "uk",
    "be", "pl", "cs", "sk", "hu", "fi", "et", "lt", "lv", "ro", "sq", "bg", "sr", "hr",
    "bs", "sl", "mk", "el", "am",
];

/// Every file, the shared ones first.
pub(in crate::transcription) fn files() -> impl Iterator<Item = &'static GgufArtifact> {
    [&VAD, &LID]
        .into_iter()
        .chain(PACKS.iter().map(|pack| &pack.file))
}

/// The files `language` runs on: its pack's, or on Auto those of every
/// language the person speaks.
pub(in crate::transcription) fn required(language: &str) -> Vec<&'static GgufArtifact> {
    let (languages, mut required) = if language == AUTO_LANGUAGE {
        (spoken_languages::among(LANGUAGES), vec![&VAD, &LID])
    } else {
        (vec![language], vec![&VAD])
    };
    for (pack, _) in languages.into_iter().filter_map(find) {
        if !required.iter().any(|file| std::ptr::eq(*file, &pack.file)) {
            required.push(&pack.file);
        }
    }
    required
}

/// The pack that reads `language`, and the pack's code for it.
pub(super) fn find(language: &str) -> Option<(&'static Pack, &'static str)> {
    PACKS.iter().find_map(|pack| {
        pack.languages
            .iter()
            .find_map(|&(code, native)| (code == language).then_some((pack, native)))
    })
}
