use dian::ubl::Amount;

#[cfg(test)]
mod tests;

const SPANISH_UNITS: [&str; 30] = [
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
const SPANISH_TENS: [&str; 7] = [
    "treinta",
    "cuarenta",
    "cincuenta",
    "sesenta",
    "setenta",
    "ochenta",
    "noventa",
];
const SPANISH_HUNDREDS: [&str; 8] = [
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seiscientos",
    "setecientos",
    "ochocientos",
    "novecientos",
];
const SPANISH_MULTIPLIER_HUNDREDS: [&str; 8] = [
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seis\u{ad}cientos",
    "sete\u{ad}cientos",
    "ocho\u{ad}cientos",
    "nove\u{ad}cientos",
];
const ENGLISH_UNITS: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const ENGLISH_TENS: [&str; 8] = [
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const ENGLISH_SCALES: [(u128, &str); 6] = [
    (1_000_000_000_000_000, "quadrillion"),
    (1_000_000_000_000, "trillion"),
    (1_000_000_000, "billion"),
    (1_000_000, "million"),
    (1_000, "thousand"),
    (100, "hundred"),
];
const THOUSAND: u128 = 1_000;
const MILLION: u128 = 1_000_000;
const SPANISH_BILLION: u128 = 1_000_000_000_000;
const DIGITS_ONLY: u128 = 1_000_000_000_000_000_000;
const CENTS: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

impl Language {
    fn words(self, number: u128) -> String {
        match self {
            Self::Spanish => spanish(number, false),
            Self::English => english(number),
        }
    }

    fn spell(self, number: Amount) -> String {
        let (minus, point) = match self {
            Self::Spanish => ("menos", "coma"),
            Self::English => ("minus", "point"),
        };
        let text = number.to_string();
        let magnitude = text.trim_start_matches('-');
        let (whole, fraction) = magnitude.split_once('.').unwrap_or((magnitude, ""));
        let fraction = fraction.trim_end_matches('0');
        let mut words = Vec::new();
        if !number.is_zero() && magnitude.len() < text.len() {
            words.push(minus.to_owned());
        }
        words.push(self.words(whole.parse().unwrap_or_default()));
        if !fraction.is_empty() {
            words.push(point.to_owned());
        }
        words.extend(
            fraction
                .bytes()
                .map(|digit| self.words(u128::from(digit - b'0'))),
        );
        words.join(" ")
    }
}

#[must_use]
pub fn spell_out(amount: Amount, currency: Option<&str>, language: Language) -> String {
    let whole = amount.floor();
    let cents = (amount - whole)
        .percent_of(Amount::whole(1))
        .unwrap_or_default()
        .rounded(CENTS);
    let (conjunction, fraction) = match language {
        Language::Spanish => ("CON", "CENTAVOS"),
        Language::English => ("AND", "CENTS"),
    };
    [
        language.spell(whole).as_str(),
        currency.unwrap_or("PESOS"),
        conjunction,
        language.spell(cents).as_str(),
        fraction,
    ]
    .join(" ")
    .to_ascii_uppercase()
}

fn position(number: u128) -> usize {
    usize::try_from(number).unwrap_or_default()
}

fn with_rest(head: String, rest: u128, separator: &str, spell: impl Fn(u128) -> String) -> String {
    if rest == 0 {
        head
    } else {
        format!("{head}{separator}{}", spell(rest))
    }
}

fn grouped(number: u128, separator: char) -> String {
    let digits = number.to_string();
    let mut grouped = String::with_capacity(digits.len() * 4 / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(separator);
        }
        grouped.push(digit);
    }
    grouped
}

fn spanish(number: u128, multiplier: bool) -> String {
    let same = |rest| spanish(rest, multiplier);
    match number {
        1 if multiplier => "un".to_owned(),
        21 if multiplier => "veintiún".to_owned(),
        0..30 => SPANISH_UNITS[position(number)].to_owned(),
        30..100 => with_rest(
            SPANISH_TENS[position(number / 10 - 3)].to_owned(),
            number % 10,
            " y ",
            same,
        ),
        100 => "cien".to_owned(),
        101..200 => format!("ciento {}", same(number - 100)),
        200..THOUSAND => {
            let names = if multiplier {
                SPANISH_MULTIPLIER_HUNDREDS
            } else {
                SPANISH_HUNDREDS
            };
            with_rest(
                names[position(number / 100 - 2)].to_owned(),
                number % 100,
                " ",
                same,
            )
        }
        THOUSAND..2_000 => with_rest("mil".to_owned(), number % THOUSAND, " ", same),
        2_000..MILLION => with_rest(
            format!("{} mil", spanish(number / THOUSAND, true)),
            number % THOUSAND,
            " ",
            same,
        ),
        MILLION..2_000_000 => with_rest("un millón".to_owned(), number % MILLION, " ", same),
        2_000_000..SPANISH_BILLION => with_rest(
            format!("{} millones", spanish(number / MILLION, true)),
            number % MILLION,
            " ",
            same,
        ),
        SPANISH_BILLION..2_000_000_000_000 => {
            with_rest("un billón".to_owned(), number % SPANISH_BILLION, " ", same)
        }
        2_000_000_000_000..DIGITS_ONLY => with_rest(
            format!("{} billones", spanish(number / SPANISH_BILLION, true)),
            number % SPANISH_BILLION,
            " ",
            same,
        ),
        DIGITS_ONLY.. => grouped(number, '.'),
    }
}

fn english(number: u128) -> String {
    match ENGLISH_SCALES
        .into_iter()
        .find(|(scale, _)| number >= *scale)
    {
        _ if number >= DIGITS_ONLY => grouped(number, ','),
        Some((scale, name)) => with_rest(
            format!("{} {name}", english(number / scale)),
            number % scale,
            " ",
            english,
        ),
        None if number >= 20 => with_rest(
            ENGLISH_TENS[position(number / 10 - 2)].to_owned(),
            number % 10,
            "-",
            english,
        ),
        None => ENGLISH_UNITS[position(number)].to_owned(),
    }
}
