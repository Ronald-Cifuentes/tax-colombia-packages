use std::fmt;
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

#[derive(Debug, Clone, Copy, Default)]
pub struct Amount {
    value: Decimal,
    truthy: bool,
}

impl Amount {
    pub const ZERO: Self = Self::numeric(Decimal::ZERO);

    const fn numeric(value: Decimal) -> Self {
        Self {
            value,
            truthy: !value.is_zero(),
        }
    }

    #[must_use]
    pub const fn whole(units: u32) -> Self {
        Self::numeric(Decimal::from_parts(units, 0, 0, false, 0))
    }

    #[must_use]
    pub fn rounded(self, decimals: u32) -> Self {
        let rounded = self
            .value
            .round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero);
        Self::numeric(if rounded.is_zero() {
            Decimal::ZERO
        } else {
            rounded
        })
    }

    #[must_use]
    pub fn fixed(self, decimals: u32) -> String {
        format!(
            "{:.precision$}",
            self.rounded(decimals).value,
            precision = decimals as usize
        )
    }

    #[must_use]
    pub fn floor(self) -> Self {
        Self::numeric(self.value.floor())
    }

    #[must_use]
    pub fn divided_by(self, divisor: Self) -> Option<Self> {
        self.value.checked_div(divisor.value).map(Self::numeric)
    }

    #[must_use]
    pub fn within(self, other: Self, tolerance: Self) -> bool {
        (self.value - other.value).abs() <= tolerance.value
    }

    #[must_use]
    pub fn is_zero(self) -> bool {
        self.value.is_zero()
    }

    #[must_use]
    pub fn is_truthy(self) -> bool {
        self.truthy
    }

    #[must_use]
    pub fn percent_of(self, base: Self) -> Option<Self> {
        self.value
            .checked_div(base.value)
            .map(|ratio| Self::numeric(ratio * Decimal::ONE_HUNDRED))
    }
}

impl std::ops::Add for Amount {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::numeric(self.value + other.value)
    }
}

impl std::ops::Sub for Amount {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::numeric(self.value - other.value)
    }
}

impl std::iter::Sum for Amount {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |total, amount| total + amount)
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.value, formatter)
    }
}

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl FromStr for Amount {
    type Err = AmountError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let trimmed = text.trim();
        let parsed = if trimmed.contains(['e', 'E']) {
            Decimal::from_scientific(trimmed)
        } else {
            Decimal::from_str(trimmed)
        };
        let truthy = !(text.is_empty() || text == "0");
        parsed
            .map(|value| Self { value, truthy })
            .map_err(|_| AmountError(trimmed.to_owned()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmountError(String);

impl fmt::Display for AmountError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "'{}' is not a numeric amount", self.0)
    }
}

impl std::error::Error for AmountError {}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(AmountVisitor)
    }
}

struct AmountVisitor;

impl Visitor<'_> for AmountVisitor {
    type Value = Amount;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a number or a numeric string")
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Amount, E> {
        Ok(Amount::numeric(Decimal::from(value)))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Amount, E> {
        Ok(Amount::numeric(Decimal::from(value)))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Amount, E> {
        value
            .to_string()
            .parse()
            .map(|parsed: Amount| Amount::numeric(parsed.value))
            .map_err(E::custom)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Amount, E> {
        value.parse().map_err(E::custom)
    }
}
