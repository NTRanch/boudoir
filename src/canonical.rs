//! Canonical JSON serialization for the template formats.
//!
//! The canonical byte form is the estate's standing one,
//! as the garment family's FORMAT.md (spec of record)
//! states it: object keys sorted, no insignificant
//! whitespace, standard string escapes (no `/` escape),
//! and numbers in the shortest round-trip decimal form.
//! The document hash covers exactly these bytes.
//!
//! The float layout follows the shortest-form convention
//! the garment catalogue manifests were frozen under —
//! verified empirically at boudoir's harvest: all 78
//! source-manifest freeze hashes reproduce under exactly
//! this form (fixed notation for decimal exponents in
//! [-4, 16), scientific `d[.ddd]e±XX` outside it, `.0`
//! appended to integral fixed forms). An earlier draft of
//! this module used a C `%.18g` form with a `/` escape;
//! it failed the first source freeze it was checked
//! against and was corrected before any landing — the
//! correction is recorded in the build record.

use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};

use crate::error::{BdrError, BdrResult};

/// Parse a JSON document with correctly-rounded numbers.
///
/// serde_json's own float parser is a fast approximate
/// path: for some 17-significant-digit inputs it lands
/// one ulp off (measured in this build: the token
/// `0.36800000000000005` parses one ulp high, which broke
/// freeze verification for two of the 78 enrolled garment
/// documents). Freeze identity is only meaningful over
/// the true values, so catalogue files are parsed here:
/// integer tokens go to i64/u64, float tokens go through
/// std's `parse::<f64>`, which is correctly rounded.
/// Structure, strings (incl. surrogate pairs), and
/// duplicate-key last-wins follow the usual JSON rules.
pub fn parse_exact(text: &str) -> BdrResult<Value> {
    let mut parser = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let value = parser.value(0)?;
    parser.ws();
    if parser.pos != parser.bytes.len() {
        return Err(BdrError::field(format!(
            "json: trailing content at byte {}",
            parser.pos
        )));
    }
    Ok(value)
}

const MAX_DEPTH: usize = 200;

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> BdrResult<u8> {
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| BdrError::field("json: unexpected end of input".to_string()))
    }

    fn value(&mut self, depth: usize) -> BdrResult<Value> {
        if depth > MAX_DEPTH {
            return Err(BdrError::field("json: nesting too deep".to_string()));
        }
        self.ws();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => Ok(Value::String(self.string()?)),
            b't' => self.literal("true", Value::Bool(true)),
            b'f' => self.literal("false", Value::Bool(false)),
            b'n' => self.literal("null", Value::Null),
            b'-' | b'0'..=b'9' => self.number(),
            other => Err(BdrError::field(format!(
                "json: unexpected byte 0x{other:02x} at {}",
                self.pos
            ))),
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> BdrResult<Value> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(BdrError::field(format!(
                "json: invalid literal at {}",
                self.pos
            )))
        }
    }

    fn object(&mut self, depth: usize) -> BdrResult<Value> {
        self.pos += 1; // {
        let mut map = Map::new();
        self.ws();
        if self.peek()? == b'}' {
            self.pos += 1;
            return Ok(Value::Object(map));
        }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            if self.peek()? != b':' {
                return Err(BdrError::field(format!(
                    "json: expected `:` at {}",
                    self.pos
                )));
            }
            self.pos += 1;
            let value = self.value(depth + 1)?;
            map.insert(key, value);
            self.ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Ok(Value::Object(map));
                }
                _ => {
                    return Err(BdrError::field(format!(
                        "json: expected `,` or `}}` at {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn array(&mut self, depth: usize) -> BdrResult<Value> {
        self.pos += 1; // [
        let mut items = Vec::new();
        self.ws();
        if self.peek()? == b']' {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            let value = self.value(depth + 1)?;
            items.push(value);
            self.ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => {
                    return Err(BdrError::field(format!(
                        "json: expected `,` or `]` at {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn string(&mut self) -> BdrResult<String> {
        if self.peek()? != b'"' {
            return Err(BdrError::field(format!(
                "json: expected a string at {}",
                self.pos
            )));
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let byte = self.peek()?;
            self.pos += 1;
            match byte {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.peek()?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let unit = self.hex4()?;
                            if (0xD800..0xDC00).contains(&unit) {
                                // High surrogate: a low one must follow.
                                if self.peek()? == b'\\' {
                                    self.pos += 1;
                                    if self.peek()? == b'u' {
                                        self.pos += 1;
                                        let low = self.hex4()?;
                                        if !(0xDC00..0xE000).contains(&low) {
                                            return Err(BdrError::field(
                                                "json: invalid low surrogate".to_string(),
                                            ));
                                        }
                                        let c = 0x10000
                                            + (((unit as u32 - 0xD800) << 10)
                                                + (low as u32 - 0xDC00));
                                        out.push(char::from_u32(c).ok_or_else(|| {
                                            BdrError::field(
                                                "json: invalid surrogate pair".to_string(),
                                            )
                                        })?);
                                        continue;
                                    }
                                }
                                return Err(BdrError::field(
                                    "json: unpaired surrogate".to_string(),
                                ));
                            }
                            if (0xDC00..0xE000).contains(&unit) {
                                return Err(BdrError::field(
                                    "json: unpaired low surrogate".to_string(),
                                ));
                            }
                            out.push(char::from_u32(unit as u32).ok_or_else(|| {
                                BdrError::field("json: invalid \\u escape".to_string())
                            })?);
                        }
                        _ => {
                            return Err(BdrError::field(format!(
                                "json: invalid escape at {}",
                                self.pos
                            )));
                        }
                    }
                }
                0x00..=0x1F => {
                    return Err(BdrError::field(
                        "json: raw control character in string".to_string(),
                    ));
                }
                _ => {
                    // Multi-byte UTF-8: copy the full sequence.
                    let start = self.pos - 1;
                    let len = if byte >= 0xF0 {
                        4
                    } else if byte >= 0xE0 {
                        3
                    } else if byte >= 0xC0 {
                        2
                    } else {
                        1
                    };
                    let end = start + len;
                    let chunk = self.bytes.get(start..end).ok_or_else(|| {
                        BdrError::field("json: truncated UTF-8 in string".to_string())
                    })?;
                    let text = std::str::from_utf8(chunk).map_err(|_| {
                        BdrError::field("json: invalid UTF-8 in string".to_string())
                    })?;
                    out.push_str(text);
                    self.pos = end;
                }
            }
        }
    }

    fn hex4(&mut self) -> BdrResult<u16> {
        let chunk = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| BdrError::field("json: truncated \\u escape".to_string()))?;
        let text = std::str::from_utf8(chunk)
            .map_err(|_| BdrError::field("json: invalid \\u escape".to_string()))?;
        let value = u16::from_str_radix(text, 16)
            .map_err(|_| BdrError::field("json: invalid \\u escape".to_string()))?;
        self.pos += 4;
        Ok(value)
    }

    fn number(&mut self) -> BdrResult<Value> {
        let start = self.pos;
        if self.peek()? == b'-' {
            self.pos += 1;
        }
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'
            )
        {
            self.pos += 1;
        }
        let token = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| BdrError::field("json: invalid number".to_string()))?;
        if !token.contains(['.', 'e', 'E']) {
            if let Ok(i) = token.parse::<i64>() {
                return Ok(Value::Number(i.into()));
            }
            if let Ok(u) = token.parse::<u64>() {
                return Ok(Value::Number(u.into()));
            }
        }
        let f: f64 = token
            .parse()
            .map_err(|_| BdrError::field(format!("json: invalid number `{token}`")))?;
        if !f.is_finite() {
            return Err(BdrError::field(format!(
                "json: number `{token}` is out of range"
            )));
        }
        Number::from_f64(f)
            .map(Value::Number)
            .ok_or_else(|| BdrError::field(format!("json: invalid number `{token}`")))
    }
}

/// Lowercase hex SHA-256 of a byte string.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The freeze hash of a document: SHA-256 of its canonical
/// bytes.
pub fn freeze_hex(document: &Value) -> String {
    sha256_hex(&canonical_bytes(document))
}

/// Serialize a JSON value to the canonical form as a
/// string (the canonical bytes are always valid UTF-8).
pub fn to_canonical_json(value: &Value) -> String {
    String::from_utf8(canonical_bytes(value)).expect("canonical form is valid UTF-8")
}

/// Serialize a JSON value to the canonical byte form.
pub fn canonical_bytes(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    write_value(value, &mut out);
    out
}

fn write_value(value: &Value, out: &mut Vec<u8>) {
    match value {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                out.extend_from_slice(i.to_string().as_bytes());
            } else if let Some(u) = n.as_u64() {
                out.extend_from_slice(u.to_string().as_bytes());
            } else if let Some(f) = n.as_f64() {
                out.extend_from_slice(fmt_f64(f).as_bytes());
            }
        }
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            out.push(b'[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_value(item, out);
            }
            out.push(b']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push(b'{');
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_string(key, out);
                out.push(b':');
                write_value(&map[*key], out);
            }
            out.push(b'}');
        }
    }
}

fn write_string(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for ch in s.chars() {
        match ch {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\u{0008}' => out.extend_from_slice(b"\\b"),
            '\u{000C}' => out.extend_from_slice(b"\\f"),
            '\n' => out.extend_from_slice(b"\\n"),
            '\r' => out.extend_from_slice(b"\\r"),
            '\t' => out.extend_from_slice(b"\\t"),
            c if (c as u32) < 0x20 => {
                out.extend_from_slice(format!("\\u{:04x}", c as u32).as_bytes());
            }
            c => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    out.push(b'"');
}

/// Shortest round-trip decimal for an f64, laid out per
/// the estate form: take the shortest digit string and
/// decimal exponent from Rust's own shortest scientific
/// formatting, then lay out fixed for exponents in
/// [-4, 16) and scientific outside that range.
fn fmt_f64(v: f64) -> String {
    if v.is_nan() {
        return "nan".to_string();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf" } else { "inf" }.to_string();
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0.0" } else { "0.0" }.to_string();
    }
    let sci = format!("{:e}", v.abs());
    let (mantissa, exp_text) = sci.split_once('e').expect("LowerExp always emits e");
    let exp: i32 = exp_text.parse().expect("exponent is an integer");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let mut body = String::new();
    if (-4..16).contains(&exp) {
        if exp >= 0 {
            let int_len = (exp + 1) as usize;
            if digits.len() <= int_len {
                body.push_str(&digits);
                body.push_str(&"0".repeat(int_len - digits.len()));
            } else {
                body.push_str(&digits[..int_len]);
                body.push('.');
                body.push_str(&digits[int_len..]);
            }
        } else {
            body.push_str("0.");
            body.push_str(&"0".repeat((-exp - 1) as usize));
            body.push_str(&digits);
        }
    } else {
        body.push_str(&digits[..1]);
        if digits.len() > 1 {
            body.push('.');
            body.push_str(&digits[1..]);
        }
        body.push('e');
        body.push(if exp < 0 { '-' } else { '+' });
        body.push_str(&format!("{:02}", exp.abs()));
    }
    if !body.contains('.') && !body.contains('e') {
        body.push_str(".0");
    }
    if v < 0.0 { format!("-{body}") } else { body }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn float_forms() {
        assert_eq!(fmt_f64(0.45), "0.45");
        assert_eq!(fmt_f64(1.0), "1.0");
        assert_eq!(fmt_f64(0.0001), "0.0001");
        assert_eq!(fmt_f64(0.00001), "1e-05");
        assert_eq!(fmt_f64(1e16), "1e+16");
        assert_eq!(fmt_f64(-0.06), "-0.06");
        assert_eq!(fmt_f64(0.5846), "0.5846");
        assert_eq!(fmt_f64(1650.0), "1650.0");
    }

    #[test]
    fn canonical_sorts_and_compacts() {
        let doc = json!({"b": 1, "a": [0.5, "x/y"]});
        assert_eq!(
            String::from_utf8(canonical_bytes(&doc)).unwrap(),
            "{\"a\":[0.5,\"x/y\"],\"b\":1}"
        );
    }
}
