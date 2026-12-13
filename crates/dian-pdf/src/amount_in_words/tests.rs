use super::*;

fn amount(text: &str) -> Amount {
    text.parse().expect("amount")
}

fn spanish_words(number: u128) -> String {
    Language::Spanish.words(number)
}

#[test]
fn spanish_numbering_follows_the_icu_rules_used_by_php_intl() {
    let expected = [
        (0, "cero"),
        (1, "uno"),
        (16, "dieciséis"),
        (17, "diecisiete"),
        (21, "veintiuno"),
        (26, "veintiséis"),
        (31, "treinta y uno"),
        (99, "noventa y nueve"),
        (100, "cien"),
        (101, "ciento uno"),
        (121, "ciento veintiuno"),
        (500, "quinientos"),
        (999, "novecientos noventa y nueve"),
        (1_000, "mil"),
        (1_001, "mil uno"),
        (2_000, "dos mil"),
        (21_000, "veintiún mil"),
        (31_021, "treinta y un mil veintiuno"),
        (101_000, "ciento un mil"),
        (117_325, "ciento diecisiete mil trescientos veinticinco"),
        (600_000, "seis\u{ad}cientos mil"),
        (921_000, "nove\u{ad}cientos veintiún mil"),
        (1_000_000, "un millón"),
        (1_000_001, "un millón uno"),
        (2_000_000, "dos millones"),
        (21_500_000, "veintiún millones quinientos mil"),
        (1_000_000_000, "mil millones"),
        (1_000_000_000_000, "un billón"),
        (1_000_000_000_007, "un billón siete"),
        (3_000_000_000_000, "tres billones"),
        (3_000_000_000_001, "tres billones uno"),
        (1_000_000_000_000_000_000, "1.000.000.000.000.000.000"),
    ];
    for (number, words) in expected {
        assert_eq!(spanish_words(number), words, "{number}");
    }
}

#[test]
fn english_cardinals_follow_the_icu_rules_used_by_php_intl() {
    let expected = [
        (0, "zero"),
        (13, "thirteen"),
        (20, "twenty"),
        (42, "forty-two"),
        (100, "one hundred"),
        (
            117_325,
            "one hundred seventeen thousand three hundred twenty-five",
        ),
        (2_000_000, "two million"),
        (3_000_000_000, "three billion"),
        (4_000_000_000_000, "four trillion"),
        (5_000_000_000_000_001, "five quadrillion one"),
        (1_000_000_000_000_000_000, "1,000,000,000,000,000,000"),
    ];
    for (number, words) in expected {
        assert_eq!(Language::English.words(number), words, "{number}");
    }
}

#[test]
fn fractions_and_negatives_are_spelled_like_icu() {
    assert_eq!(Language::Spanish.spell(amount("0.5")), "cero coma cinco");
    assert_eq!(
        Language::Spanish.spell(amount("1.25")),
        "uno coma dos cinco"
    );
    assert_eq!(
        Language::Spanish.spell(amount("0.05")),
        "cero coma cero cinco"
    );
    assert_eq!(Language::Spanish.spell(amount("50.00")), "cincuenta");
    assert_eq!(Language::Spanish.spell(amount("-6")), "menos seis");
    assert_eq!(
        Language::English.spell(amount("-0.5")),
        "minus zero point five"
    );
    assert_eq!(Language::English.spell(amount("-0")), "zero");
}

#[test]
fn amounts_are_spelled_like_apidian_number_spell_out() {
    assert_eq!(
        spell_out(amount("117325.00"), None, Language::Spanish),
        "CIENTO DIECISIETE MIL TRESCIENTOS VEINTICINCO PESOS CON CERO CENTAVOS"
    );
    assert_eq!(
        spell_out(
            amount("1016.16"),
            Some("Peso colombiano"),
            Language::Spanish
        ),
        "MIL DIECISéIS PESO COLOMBIANO CON DIECISéIS CENTAVOS"
    );
    assert_eq!(
        spell_out(
            amount("21.5"),
            Some("Dólar estadounidense"),
            Language::English
        ),
        "TWENTY-ONE DóLAR ESTADOUNIDENSE AND FIFTY CENTS"
    );
    assert_eq!(
        spell_out(amount("-5.5"), None, Language::Spanish),
        "MENOS SEIS PESOS CON CINCUENTA CENTAVOS"
    );
    assert_eq!(
        spell_out(amount("0.005"), None, Language::English),
        "ZERO PESOS AND ZERO POINT FIVE CENTS"
    );
}

#[test]
fn every_amount_spelled_by_apidian_is_reproduced() {
    for line in include_str!("../../tests/fixtures/apidian/amount-in-words.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let currency = fields[1]
            .parse()
            .ok()
            .and_then(|id| dian::catalog::type_currencies().get(id))
            .map(|currency| currency.name);
        let language = if fields[2] == "en" {
            Language::English
        } else {
            Language::Spanish
        };
        assert_eq!(
            spell_out(amount(fields[0]), currency, language),
            fields[3],
            "{line}"
        );
    }
}
