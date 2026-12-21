//! A person's own phone number: any country, stored in E.164 form, never verified.

/// Every country a phone number may belong to, with its international calling code.
///
/// Countries go by ISO 3166 alpha-2 code (plus `XK`, which phone systems use for Kosovo).
/// Countries that share
/// a calling plan (`+1`, `+7`, `+44`, ...) list the shared code. Kept in the same order and
/// with the same entries as the panel's `src/data/callingCodes.ts`.
pub const CALLING_CODES: &[(&str, &str)] = &[
    ("AD", "376"),
    ("AE", "971"),
    ("AF", "93"),
    ("AG", "1"),
    ("AI", "1"),
    ("AL", "355"),
    ("AM", "374"),
    ("AO", "244"),
    ("AQ", "672"),
    ("AR", "54"),
    ("AS", "1"),
    ("AT", "43"),
    ("AU", "61"),
    ("AW", "297"),
    ("AX", "358"),
    ("AZ", "994"),
    ("BA", "387"),
    ("BB", "1"),
    ("BD", "880"),
    ("BE", "32"),
    ("BF", "226"),
    ("BG", "359"),
    ("BH", "973"),
    ("BI", "257"),
    ("BJ", "229"),
    ("BL", "590"),
    ("BM", "1"),
    ("BN", "673"),
    ("BO", "591"),
    ("BQ", "599"),
    ("BR", "55"),
    ("BS", "1"),
    ("BT", "975"),
    ("BW", "267"),
    ("BY", "375"),
    ("BZ", "501"),
    ("CA", "1"),
    ("CC", "61"),
    ("CD", "243"),
    ("CF", "236"),
    ("CG", "242"),
    ("CH", "41"),
    ("CI", "225"),
    ("CK", "682"),
    ("CL", "56"),
    ("CM", "237"),
    ("CN", "86"),
    ("CO", "57"),
    ("CR", "506"),
    ("CU", "53"),
    ("CV", "238"),
    ("CW", "599"),
    ("CX", "61"),
    ("CY", "357"),
    ("CZ", "420"),
    ("DE", "49"),
    ("DJ", "253"),
    ("DK", "45"),
    ("DM", "1"),
    ("DO", "1"),
    ("DZ", "213"),
    ("EC", "593"),
    ("EE", "372"),
    ("EG", "20"),
    ("EH", "212"),
    ("ER", "291"),
    ("ES", "34"),
    ("ET", "251"),
    ("FI", "358"),
    ("FJ", "679"),
    ("FK", "500"),
    ("FM", "691"),
    ("FO", "298"),
    ("FR", "33"),
    ("GA", "241"),
    ("GB", "44"),
    ("GD", "1"),
    ("GE", "995"),
    ("GF", "594"),
    ("GG", "44"),
    ("GH", "233"),
    ("GI", "350"),
    ("GL", "299"),
    ("GM", "220"),
    ("GN", "224"),
    ("GP", "590"),
    ("GQ", "240"),
    ("GR", "30"),
    ("GS", "500"),
    ("GT", "502"),
    ("GU", "1"),
    ("GW", "245"),
    ("GY", "592"),
    ("HK", "852"),
    ("HN", "504"),
    ("HR", "385"),
    ("HT", "509"),
    ("HU", "36"),
    ("ID", "62"),
    ("IE", "353"),
    ("IL", "972"),
    ("IM", "44"),
    ("IN", "91"),
    ("IO", "246"),
    ("IQ", "964"),
    ("IR", "98"),
    ("IS", "354"),
    ("IT", "39"),
    ("JE", "44"),
    ("JM", "1"),
    ("JO", "962"),
    ("JP", "81"),
    ("KE", "254"),
    ("KG", "996"),
    ("KH", "855"),
    ("KI", "686"),
    ("KM", "269"),
    ("KN", "1"),
    ("KP", "850"),
    ("KR", "82"),
    ("KW", "965"),
    ("KY", "1"),
    ("KZ", "7"),
    ("LA", "856"),
    ("LB", "961"),
    ("LC", "1"),
    ("LI", "423"),
    ("LK", "94"),
    ("LR", "231"),
    ("LS", "266"),
    ("LT", "370"),
    ("LU", "352"),
    ("LV", "371"),
    ("LY", "218"),
    ("MA", "212"),
    ("MC", "377"),
    ("MD", "373"),
    ("ME", "382"),
    ("MF", "590"),
    ("MG", "261"),
    ("MH", "692"),
    ("MK", "389"),
    ("ML", "223"),
    ("MM", "95"),
    ("MN", "976"),
    ("MO", "853"),
    ("MP", "1"),
    ("MQ", "596"),
    ("MR", "222"),
    ("MS", "1"),
    ("MT", "356"),
    ("MU", "230"),
    ("MV", "960"),
    ("MW", "265"),
    ("MX", "52"),
    ("MY", "60"),
    ("MZ", "258"),
    ("NA", "264"),
    ("NC", "687"),
    ("NE", "227"),
    ("NF", "672"),
    ("NG", "234"),
    ("NI", "505"),
    ("NL", "31"),
    ("NO", "47"),
    ("NP", "977"),
    ("NR", "674"),
    ("NU", "683"),
    ("NZ", "64"),
    ("OM", "968"),
    ("PA", "507"),
    ("PE", "51"),
    ("PF", "689"),
    ("PG", "675"),
    ("PH", "63"),
    ("PK", "92"),
    ("PL", "48"),
    ("PM", "508"),
    ("PN", "64"),
    ("PR", "1"),
    ("PS", "970"),
    ("PT", "351"),
    ("PW", "680"),
    ("PY", "595"),
    ("QA", "974"),
    ("RE", "262"),
    ("RO", "40"),
    ("RS", "381"),
    ("RU", "7"),
    ("RW", "250"),
    ("SA", "966"),
    ("SB", "677"),
    ("SC", "248"),
    ("SD", "249"),
    ("SE", "46"),
    ("SG", "65"),
    ("SH", "290"),
    ("SI", "386"),
    ("SJ", "47"),
    ("SK", "421"),
    ("SL", "232"),
    ("SM", "378"),
    ("SN", "221"),
    ("SO", "252"),
    ("SR", "597"),
    ("SS", "211"),
    ("ST", "239"),
    ("SV", "503"),
    ("SX", "1"),
    ("SY", "963"),
    ("SZ", "268"),
    ("TC", "1"),
    ("TD", "235"),
    ("TF", "262"),
    ("TG", "228"),
    ("TH", "66"),
    ("TJ", "992"),
    ("TK", "690"),
    ("TL", "670"),
    ("TM", "993"),
    ("TN", "216"),
    ("TO", "676"),
    ("TR", "90"),
    ("TT", "1"),
    ("TV", "688"),
    ("TW", "886"),
    ("TZ", "255"),
    ("UA", "380"),
    ("UG", "256"),
    ("US", "1"),
    ("UY", "598"),
    ("UZ", "998"),
    ("VA", "39"),
    ("VC", "1"),
    ("VE", "58"),
    ("VG", "1"),
    ("VI", "1"),
    ("VN", "84"),
    ("VU", "678"),
    ("WF", "681"),
    ("WS", "685"),
    ("XK", "383"),
    ("YE", "967"),
    ("YT", "262"),
    ("ZA", "27"),
    ("ZM", "260"),
    ("ZW", "263"),
];

/// Why a phone number was refused; the value is the API error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Not `+` and 8 to 15 digits, or not under the country's calling code.
    Invalid,
    /// A country that is not in [`CALLING_CODES`], or a number without one.
    Country,
}

impl Refusal {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Invalid => "phone_invalid",
            Self::Country => "phone_country",
        }
    }
}

/// The calling code of a country, `None` for one not in the table.
#[must_use]
pub fn calling_code(country: &str) -> Option<&'static str> {
    CALLING_CODES
        .binary_search_by(|(code, _)| (*code).cmp(country))
        .ok()
        .map(|at| CALLING_CODES[at].1)
}

/// The number in E.164 form and its country, `None` when the number is empty (which clears
/// it).
///
/// Spaces, dashes, dots and brackets are dropped first. What is left must be `+` and 8 to 15
/// digits that start with the country's calling code.
///
/// # Errors
///
/// [`Refusal::Invalid`] for a malformed number, [`Refusal::Country`] for an unknown or
/// missing country.
pub fn normalize(
    phone: &str,
    country: Option<&str>,
) -> Result<Option<(String, &'static str)>, Refusal> {
    let phone: String = phone
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '.' | '(' | ')'))
        .collect();
    if phone.is_empty() {
        return Ok(None);
    }
    let country = country
        .map(str::trim)
        .map(str::to_ascii_uppercase)
        .and_then(|country| {
            CALLING_CODES
                .iter()
                .find(|(code, _)| *code == country)
                .copied()
        })
        .ok_or(Refusal::Country)?;
    let digits = phone.strip_prefix('+').ok_or(Refusal::Invalid)?;
    if !(8..=15).contains(&digits.len())
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
        || !digits.starts_with(country.1)
    {
        return Err(Refusal::Invalid);
    }
    Ok(Some((phone, country.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_and_unique() {
        assert!(CALLING_CODES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(CALLING_CODES.iter().all(|(country, code)| {
            country.len() == 2
                && country.bytes().all(|byte| byte.is_ascii_uppercase())
                && (1..=4).contains(&code.len())
                && code.bytes().all(|byte| byte.is_ascii_digit())
        }));
        assert_eq!(calling_code("IN"), Some("91"));
        assert_eq!(calling_code("US"), Some("1"));
        assert_eq!(calling_code("ZZ"), None);
    }

    #[test]
    fn numbers_are_normalized() {
        assert_eq!(
            normalize(" +91 98765-43210 ", Some("in")),
            Ok(Some(("+919876543210".to_owned(), "IN")))
        );
        assert_eq!(
            normalize("+1 (415) 555.0100", Some("US")),
            Ok(Some(("+14155550100".to_owned(), "US")))
        );
        assert_eq!(normalize("  ", None), Ok(None));
    }

    #[test]
    fn bad_numbers_are_refused() {
        assert_eq!(normalize("9876543210", Some("IN")), Err(Refusal::Invalid));
        assert_eq!(normalize("+91 123", Some("IN")), Err(Refusal::Invalid));
        assert_eq!(
            normalize("+9198765432101234", Some("IN")),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            normalize("+91987654321a", Some("IN")),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            normalize("+449876543210", Some("IN")),
            Err(Refusal::Invalid)
        );
        assert_eq!(
            normalize("+919876543210", Some("ZZ")),
            Err(Refusal::Country)
        );
        assert_eq!(normalize("+919876543210", None), Err(Refusal::Country));
    }
}
