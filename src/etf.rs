//! Erlang External Term Format (erlpack) support for Discord's `encoding=etf`
//! WebSocket transport.
//!
//! Decoding borrows every term straight out of the incoming frame buffer; only
//! the small arena used to build outgoing terms is allocated per message. The
//! JSON mapping matches Discord's erlpack: strings are binaries, `nil`/booleans
//! are atoms, map keys are binaries and integers that do not fit in `i32` are
//! encoded as big integers (snowflake IDs must not lose precision).

use bumpalo::Bump;
use fasteetf::{AtomUtf8, Limits, ParseOptions, Term, encode_to_vec, parse_etf};
use serde_json::{Map, Number, Value};

/// Decode an ETF frame into the JSON representation our RPC handler understands.
pub fn decode_to_json(input: &[u8]) -> anyhow::Result<String> {
    let arena = Bump::<16>::with_min_align_and_capacity(input.len().max(256));
    arena.set_allocation_limit(Some(input.len().saturating_mul(4).max(1024)));

    let options = ParseOptions {
        input,
        ast_arena: &arena,
        limits: Limits::default(),
    };
    let term = parse_etf(options)?;
    Ok(serde_json::to_string(&term_to_json(&term)?)?)
}

/// Encode a JSON payload as an erlpack-compatible ETF frame.
pub fn encode_json(json: &str) -> anyhow::Result<Vec<u8>> {
    let value: Value = serde_json::from_str(json)?;
    let arena = Bump::<16>::with_min_align_and_capacity(json.len().max(256));
    arena.set_allocation_limit(Some(json.len().saturating_mul(4).max(1024)));

    let term = json_to_term(&value, &arena)?;
    Ok(encode_to_vec(&term)?)
}

fn atom(bytes: &str) -> Term<'_> {
    Term::Atom(AtomUtf8(bytes.as_bytes()))
}

fn json_to_term<'a>(value: &'a Value, arena: &'a Bump<16>) -> anyhow::Result<Term<'a>> {
    Ok(match value {
        Value::Null => atom("nil"),
        Value::Bool(true) => atom("true"),
        Value::Bool(false) => atom("false"),
        Value::Number(number) => {
            if let Some(int) = number.as_i64()
                && let Ok(small) = i32::try_from(int)
            {
                Term::Int(small)
            } else if let Some(uint) = number.as_u64() {
                big_integer(uint, false, arena)?
            } else if let Some(int) = number.as_i64() {
                big_integer(int.unsigned_abs(), true, arena)?
            } else {
                Term::Float(
                    number
                        .as_f64()
                        .ok_or_else(|| anyhow::anyhow!("invalid number"))?,
                )
            }
        }
        Value::String(text) => Term::Binary(text.as_bytes()),
        Value::Array(values) => {
            let mut terms = Vec::with_capacity(values.len());
            for value in values {
                terms.push(json_to_term(value, arena)?);
            }
            Term::List(arena.alloc_slice_fill_iter(terms))
        }
        Value::Object(entries) => {
            let mut pairs = Vec::with_capacity(entries.len());
            for (key, value) in entries {
                pairs.push((Term::Binary(key.as_bytes()), json_to_term(value, arena)?));
            }
            Term::Map(arena.alloc_slice_fill_iter(pairs))
        }
    })
}

fn big_integer<'a>(
    magnitude: u64,
    negative: bool,
    arena: &'a Bump<16>,
) -> anyhow::Result<Term<'a>> {
    let mut digits = Vec::with_capacity(8);
    let mut remaining = magnitude;
    while remaining != 0 {
        digits.push((remaining & 0xFF) as u8);
        remaining >>= 8;
    }
    if digits.is_empty() {
        digits.push(0);
    }
    Ok(Term::BigInt {
        sign: u8::from(negative),
        digits: arena.alloc_slice_fill_iter(digits),
    })
}

fn big_int_value(sign: u8, digits: &[u8]) -> anyhow::Result<Value> {
    let mut value: u128 = 0;
    for (index, digit) in digits.iter().enumerate() {
        value |= u128::from(*digit) << (index * 8);
    }
    if sign == 1 {
        i64::try_from(-(value as i128))
            .map(Value::from)
            .map_err(|_| anyhow::anyhow!("ETF big integer out of range"))
    } else if value <= u64::MAX as u128 {
        Ok(Value::from(value as u64))
    } else {
        anyhow::bail!("ETF big integer out of range")
    }
}

fn term_to_json(term: &Term<'_>) -> anyhow::Result<Value> {
    Ok(match term {
        Term::Atom(name) => match name.as_str() {
            Ok("nil") => Value::Null,
            Ok("true") => Value::Bool(true),
            Ok("false") => Value::Bool(false),
            Ok(text) => Value::String(text.to_owned()),
            Err(_) => Value::Null,
        },
        Term::Int(value) => Value::from(*value),
        Term::BigInt { sign, digits } => big_int_value(*sign, digits)?,
        Term::Float(value) => Number::from_f64(*value)
            .map(Value::Number)
            .ok_or_else(|| anyhow::anyhow!("ETF float is not finite"))?,
        Term::Binary(bytes) | Term::String(bytes) => {
            Value::String(String::from_utf8_lossy(bytes).into_owned())
        }
        Term::BitBinary { data, .. } => Value::String(String::from_utf8_lossy(data).into_owned()),
        Term::List(values) | Term::ImproperList(values) | Term::Tuple(values) => Value::Array(
            values
                .iter()
                .map(term_to_json)
                .collect::<anyhow::Result<Vec<_>>>()?,
        ),
        Term::Map(pairs) => {
            let mut object = Map::new();
            for (key, value) in pairs.iter() {
                let key = match term_to_json(key)? {
                    Value::String(key) => key,
                    Value::Number(key) => key.to_string(),
                    other => other.to_string(),
                };
                object.insert(key, term_to_json(value)?);
            }
            Value::Object(object)
        }
        other => anyhow::bail!("unsupported ETF term in RPC payload: {other:?}"),
    })
}

#[cfg(test)]
mod tests {
    use super::{decode_to_json, encode_json};

    #[test]
    fn etf_json_roundtrip() {
        let json = r#"{"cmd":"SET_ACTIVITY","args":{"pid":42,"activity":{"name":"test","buttons":[]}},"nonce":null}"#;
        let encoded = encode_json(json).expect("encode");
        assert_eq!(encoded[0], 131, "ETF magic byte");
        let decoded = decode_to_json(&encoded).expect("decode");
        let left: serde_json::Value = serde_json::from_str(json).unwrap();
        let right: serde_json::Value = serde_json::from_str(&decoded).unwrap();
        assert_eq!(left, right);
    }

    #[test]
    fn etf_preserves_snowflake_ids() {
        let json = r#"{"application_id":"1045800378228281345","flags":0}"#;
        let encoded = encode_json(json).expect("encode");
        assert_eq!(decode_to_json(&encoded).unwrap(), json);
    }

    #[test]
    fn etf_rejects_truncated_input() {
        assert!(decode_to_json(&[131, 116, 0, 0]).is_err());
    }
}
