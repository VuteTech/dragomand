// SPDX-FileCopyrightText: 2026 Blagovest Petrov <blagovest@petrovs.info>
// SPDX-FileCopyrightText: 2026 Vute Tech Ltd. <https://vute.tech>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Language identification for `DetectLanguage`: trigram statistics
//! (whatlang), fully offline, no model files, microseconds per call.

use whatlang::{Detector, Lang};

/// The outcome of a detection.
#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    /// A language code as the providers use it ("bg", "zh-Hant"); `None`
    /// when the text gives nothing to go on.
    pub language: Option<String>,
    /// 0 to 1.
    pub confidence: f64,
    /// Whether the detector trusts its answer (enough text, a clear lead).
    pub reliable: bool,
}

/// The provider's language code for a whatlang language.
fn code(lang: Lang) -> &'static str {
    match lang {
        Lang::Afr => "af",
        Lang::Aka => "ak",
        Lang::Amh => "am",
        Lang::Ara => "ar",
        Lang::Aze => "az",
        Lang::Bel => "be",
        Lang::Ben => "bn",
        Lang::Bul => "bg",
        Lang::Cat => "ca",
        Lang::Ces => "cs",
        Lang::Cmn => "zh",
        Lang::Cym => "cy",
        Lang::Dan => "da",
        Lang::Deu => "de",
        Lang::Ell => "el",
        Lang::Eng => "en",
        Lang::Epo => "eo",
        Lang::Est => "et",
        Lang::Fin => "fi",
        Lang::Fra => "fr",
        Lang::Guj => "gu",
        Lang::Heb => "he",
        Lang::Hin => "hi",
        Lang::Hrv => "hr",
        Lang::Hun => "hu",
        Lang::Hye => "hy",
        Lang::Ind => "id",
        Lang::Ita => "it",
        Lang::Jav => "jv",
        Lang::Jpn => "ja",
        Lang::Kan => "kn",
        Lang::Kat => "ka",
        Lang::Khm => "km",
        Lang::Kor => "ko",
        Lang::Lat => "la",
        Lang::Lav => "lv",
        Lang::Lit => "lt",
        Lang::Mal => "ml",
        Lang::Mar => "mr",
        Lang::Mkd => "mk",
        Lang::Mya => "my",
        Lang::Nep => "ne",
        Lang::Nld => "nl",
        Lang::Nob => "nb",
        Lang::Ori => "or",
        Lang::Pan => "pa",
        Lang::Pes => "fa",
        Lang::Pol => "pl",
        Lang::Por => "pt",
        Lang::Ron => "ro",
        Lang::Rus => "ru",
        Lang::Sin => "si",
        Lang::Slk => "sk",
        Lang::Slv => "sl",
        Lang::Sna => "sn",
        Lang::Spa => "es",
        Lang::Srp => "sr",
        Lang::Swe => "sv",
        Lang::Tam => "ta",
        Lang::Tel => "te",
        Lang::Tgl => "tl",
        Lang::Tha => "th",
        Lang::Tuk => "tk",
        Lang::Tur => "tr",
        Lang::Ukr => "uk",
        Lang::Urd => "ur",
        Lang::Uzb => "uz",
        Lang::Vie => "vi",
        Lang::Yid => "yi",
        Lang::Zul => "zu",
    }
}

/// The whatlang language for a provider code; the script subtag of
/// Chinese is resolved after detection.
fn lang(code: &str) -> Option<Lang> {
    let primary = code.split(['-', '_']).next().unwrap_or(code);
    Lang::all()
        .iter()
        .copied()
        .find(|&l| self::code(l) == primary)
}

/// Simplified or Traditional Chinese, by characters only one script uses.
fn chinese_variant(text: &str) -> &'static str {
    const SIMPLIFIED: &str =
        "们这个来时说国为会学对发经么还过后里点开见问长间无与关当实现头样话电车门东语";
    const TRADITIONAL: &str =
        "們這個來時說國為會學對發經麼還過後裡點開見問長間無與關當實現頭樣話電車門東語";
    let count = |set: &str| text.chars().filter(|c| set.contains(*c)).count();
    if count(TRADITIONAL) > count(SIMPLIFIED) {
        "zh-Hant"
    } else {
        "zh-Hans"
    }
}

/// Uyghur, which the trigram detector does not know: Arabic-script text
/// that uses the vowel letters Uyghur adds to the script (ې ۈ ۋ ۆ ە).
/// Arabic, Persian and Urdu use none of them. Returns the share of letters
/// that are Uyghur-only when there are enough to be sure.
fn uyghur(text: &str) -> Option<f64> {
    const UYGHUR_ONLY: [char; 5] = ['\u{06D0}', '\u{06C8}', '\u{06CB}', '\u{06C6}', '\u{06D5}'];
    let arabic_script = |c: char| ('\u{0600}'..='\u{06FF}').contains(&c) && c.is_alphabetic();
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    let arabic = text.chars().filter(|&c| arabic_script(c)).count();
    let marked = text.chars().filter(|c| UYGHUR_ONLY.contains(c)).count();
    // Mostly Arabic script, and at least two of Uyghur's own letters.
    (letters > 0 && arabic * 2 > letters && marked >= 2).then(|| marked as f64 / arabic as f64)
}

/// Detects the language of `text`, restricted to `candidates` (provider
/// codes) when any are given. Candidates the detector does not know are
/// ignored; when none of them is known, nothing is detected.
pub fn detect(text: &str, candidates: &[String]) -> Detection {
    let nothing = Detection {
        language: None,
        confidence: 0.0,
        reliable: false,
    };
    let uyghur_allowed = candidates.is_empty() || candidates.iter().any(|c| c == "ug");
    if uyghur_allowed && let Some(share) = uyghur(text) {
        // Uyghur letters are frequent: about one letter in four in running
        // text, so a tenth is already a clear signal.
        return Detection {
            language: Some("ug".to_owned()),
            confidence: (share * 4.0).clamp(0.5, 1.0),
            reliable: share >= 0.1,
        };
    }
    let detector = if candidates.is_empty() {
        Detector::new()
    } else {
        let mut allowed: Vec<Lang> = candidates.iter().filter_map(|c| lang(c)).collect();
        allowed.sort_by_key(|l| l.code());
        allowed.dedup();
        if allowed.is_empty() {
            return nothing;
        }
        Detector::with_allowlist(allowed)
    };
    let Some(info) = detector.detect(text) else {
        return nothing;
    };
    let language = match info.lang() {
        Lang::Cmn => chinese_variant(text),
        other => code(other),
    };
    Detection {
        language: Some(language.to_owned()),
        confidence: info.confidence().clamp(0.0, 1.0),
        reliable: info.is_reliable(),
    }
}

#[cfg(test)]
mod tests {
    use super::detect;

    /// The languages Mozilla publishes models for (December 2026).
    fn mozilla_languages() -> Vec<String> {
        "af ar az be bg bn bs ca cs da de el en es et eu fa fi fr gl gu he hi hr hu id is it ja kn ko lt lv ml mr ms nb nl pl pt ro ru sk sl sq sr sv ta te th tl tr ug uk ur vi zh-Hans zh-Hant"
            .split(' ')
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn detects_common_languages() {
        let known = mozilla_languages();
        for text in [
            "Добро утро, как си днес? Времето е прекрасно.",
            "Котката спи на дивана в хола.",
            "Утре ще ходим на планина с приятели.",
        ] {
            let bulgarian = detect(text, &known);
            assert_eq!(bulgarian.language.as_deref(), Some("bg"), "{text}");
        }
        let english = detect(
            "Good morning, how are you today? The weather is lovely.",
            &known,
        );
        assert_eq!(english.language.as_deref(), Some("en"));
        assert!(english.reliable);
    }

    #[test]
    fn candidates_restrict_the_answer() {
        let text = "Добро утро, как си днес?";
        let restricted = detect(text, &["ru".into(), "uk".into()]);
        assert!(matches!(restricted.language.as_deref(), Some("ru" | "uk")));
        assert_eq!(detect(text, &["xx".into()]).language, None);
    }

    #[test]
    fn tells_chinese_scripts_apart() {
        assert_eq!(
            detect("我们这个时候说话", &[]).language.as_deref(),
            Some("zh-Hans")
        );
        assert_eq!(
            detect("我們這個時候說話", &[]).language.as_deref(),
            Some("zh-Hant")
        );
        assert_eq!(
            detect("我們這個時候說話", &["zh-Hant".into(), "ja".into()])
                .language
                .as_deref(),
            Some("zh-Hant")
        );
    }

    #[test]
    fn detects_uyghur_and_leaves_arabic_alone() {
        let known = mozilla_languages();
        let uyghur = detect(
            "ياخشىمۇسىز، بۈگۈن ھاۋا ناھايىتى ياخشى. مەن مەكتەپكە بارىمەن.",
            &known,
        );
        assert_eq!(uyghur.language.as_deref(), Some("ug"));
        assert!(uyghur.reliable);
        let arabic = detect("صباح الخير، كيف حالك اليوم؟ الطقس جميل جدا.", &known);
        assert_eq!(arabic.language.as_deref(), Some("ar"));
        let persian = detect(
            "صبح بخیر، امروز حال شما چطور است؟ هوا خیلی خوب است.",
            &known,
        );
        assert_eq!(persian.language.as_deref(), Some("fa"));
        let urdu = detect("صبح بخیر، آج آپ کیسے ہیں؟ موسم بہت اچھا ہے۔", &known);
        assert_eq!(urdu.language.as_deref(), Some("ur"));
        // Not offered when the caller rules it out.
        let excluded = detect(
            "ياخشىمۇسىز، بۈگۈن ھاۋا ناھايىتى ياخشى.",
            &["ar".into(), "fa".into()],
        );
        assert_ne!(excluded.language.as_deref(), Some("ug"));
    }

    #[test]
    fn detects_the_new_languages() {
        let known = mozilla_languages();
        let tagalog = detect(
            "Magandang umaga po, kumusta kayo ngayong araw? Maganda ang panahon.",
            &known,
        );
        assert_eq!(tagalog.language.as_deref(), Some("tl"));
        let belarusian = detect(
            "Добрай раніцы, як у вас справы сёння? Надвор'е цудоўнае.",
            &known,
        );
        assert_eq!(belarusian.language.as_deref(), Some("be"));
    }

    #[test]
    fn no_letters_no_language() {
        assert_eq!(detect("12345 !!!", &[]).language, None);
    }
}
