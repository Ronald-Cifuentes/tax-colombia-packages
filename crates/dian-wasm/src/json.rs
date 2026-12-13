use serde_json::{Value, json};

pub(crate) trait Json {
    fn json(&self) -> Value;
}

macro_rules! scalars {
    ($($scalar:ty),+) => {
        $(
            impl Json for $scalar {
                fn json(&self) -> Value {
                    Value::from(*self)
                }
            }
        )+
    };
}

scalars!(bool, i32, i64, u32, f64, &'static str);

impl Json for String {
    fn json(&self) -> Value {
        Value::from(self.as_str())
    }
}

impl<T: Json> Json for Option<T> {
    fn json(&self) -> Value {
        self.as_ref().map_or(Value::Null, Json::json)
    }
}

impl<T: Json> Json for Vec<T> {
    fn json(&self) -> Value {
        self.iter().map(Json::json).collect()
    }
}

impl<A: Json, B: Json> Json for (A, B) {
    fn json(&self) -> Value {
        json!([self.0.json(), self.1.json()])
    }
}

macro_rules! objects {
    ($($object:ty { $($field:ident),+ })+) => {
        $(
            impl $crate::json::Json for $object {
                fn json(&self) -> serde_json::Value {
                    [$((stringify!($field).to_owned(), $crate::json::Json::json(&self.$field))),+]
                        .into_iter()
                        .collect::<serde_json::Map<_, _>>()
                        .into()
                }
            }
        )+
    };
}

pub(crate) use objects;
