//! ডাটাবেসের সারি node-postgres-এর মতো JSON-এ: BIGINT ও NUMERIC লেখা হিসেবে, সময় {"$d": মিলিসেকেন্ড} (js/page.js সেটাকে Date বানায়)।
use serde_json::{json, Map, Value};
use tokio_postgres::types::{FromSql, ToSql, Type};
use tokio_postgres::{GenericClient, Row};

use crate::db::Noted;

type Failed = Box<dyn std::error::Error + Sync + Send>;
struct Cell(Value);

const DAY_MS: i64 = 86_400_000;
/// ১৯৭০ থেকে ২০০০-এর ১ জানুয়ারি
const EPOCH_MS: i64 = 10_957 * DAY_MS;

fn numeric(raw: &[u8]) -> Option<String> {
    let at = |i: usize| raw.get(i * 2..i * 2 + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let (count, weight, sign, scale) = (at(0)? as usize, at(1)? as i16 as i32, at(2)?, at(3)? as usize);
    if sign == 0xC000 {
        return Some("NaN".into());
    }
    if sign != 0 && sign != 0x4000 {
        return None;
    }
    let group = |i: i32| if i >= 0 && (i as usize) < count { at(4 + i as usize) } else { Some(0) };
    let mut s = String::new();
    for i in 0..=weight.max(0) {
        let d = if weight < 0 { 0 } else { group(i)? };
        s += &if s.is_empty() { if d == 0 && i < weight { String::new() } else { d.to_string() } } else { format!("{d:04}") };
    }
    if scale > 0 {
        let mut frac = String::new();
        let mut i = weight + 1;
        if weight < 0 {
            frac = "0000".repeat((-weight - 1) as usize);
            i = 0;
        }
        while frac.len() < scale {
            frac += &format!("{:04}", group(i)?);
            i += 1;
        }
        s = format!("{s}.{}", &frac[..scale]);
    }
    Some(if sign == 0x4000 { format!("-{s}") } else { s })
}

impl<'a> FromSql<'a> for Cell {
    fn from_sql(ty: &Type, raw: &'a [u8]) -> Result<Self, Failed> {
        let moment = |ms: i64| json!({ "$d": ms });
        Ok(Cell(match *ty {
            Type::BOOL => bool::from_sql(ty, raw)?.into(),
            Type::INT2 => i16::from_sql(ty, raw)?.into(),
            Type::INT4 => i32::from_sql(ty, raw)?.into(),
            Type::OID => u32::from_sql(ty, raw)?.into(),
            Type::INT8 => i64::from_sql(ty, raw)?.to_string().into(),
            Type::FLOAT8 => livo_core::js::num(f64::from_sql(ty, raw)?),
            Type::FLOAT4 => livo_core::js::num(f32::from_sql(ty, raw)?.to_string().parse::<f64>()?),
            Type::NUMERIC => numeric(raw).ok_or("numeric")?.into(),
            Type::JSON | Type::JSONB => Value::from_sql(ty, raw)?,
            Type::TIMESTAMP | Type::TIMESTAMPTZ => {
                let us = i64::from_be_bytes(raw.try_into()?);
                if us == i64::MAX || us == i64::MIN {
                    return Err("infinity".into());
                }
                moment(us.div_euclid(1000) + EPOCH_MS)
            }
            Type::DATE => moment(i64::from(i32::from_be_bytes(raw.try_into()?)) * DAY_MS + EPOCH_MS),
            Type::TEXT_ARRAY | Type::VARCHAR_ARRAY => Vec::<Option<String>>::from_sql(ty, raw)?.into(),
            Type::INT4_ARRAY => Vec::<Option<i32>>::from_sql(ty, raw)?.into(),
            Type::UUID => {
                let h: String = raw.iter().map(|b| format!("{b:02x}")).collect();
                [h.get(..8), h.get(8..12), h.get(12..16), h.get(16..20), h.get(20..)].into_iter().collect::<Option<Vec<_>>>().ok_or("uuid")?.join("-").into()
            }
            _ => std::str::from_utf8(raw)?.into(),
        }))
    }
    fn from_sql_null(_: &Type) -> Result<Self, Failed> {
        Ok(Cell(Value::Null))
    }
    fn accepts(ty: &Type) -> bool {
        matches!(
            *ty,
            Type::BOOL | Type::INT2 | Type::INT4 | Type::OID | Type::INT8 | Type::FLOAT4 | Type::FLOAT8 | Type::NUMERIC | Type::JSON | Type::JSONB | Type::TIMESTAMP | Type::TIMESTAMPTZ | Type::DATE
                | Type::TEXT_ARRAY | Type::VARCHAR_ARRAY | Type::INT4_ARRAY | Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::UUID
        )
    }
}

pub type Args<'a> = [&'a (dyn ToSql + Sync)];

fn object(r: &Row) -> Option<Value> {
    let mut m = Map::new();
    for (i, c) in r.columns().iter().enumerate() {
        m.insert(c.name().into(), r.try_get::<_, Cell>(i).noted()?.0);
    }
    Some(Value::Object(m))
}
/// pool.query(...).rows
pub async fn rows(db: &impl GenericClient, sql: &str, args: &Args<'_>) -> Option<Vec<Value>> {
    db.query(sql, args).await.noted()?.iter().map(object).collect()
}
/// প্রথম সারি; না থাকলে Null
pub async fn first(db: &impl GenericClient, sql: &str, args: &Args<'_>) -> Option<Value> {
    Some(rows(db, sql, args).await?.into_iter().next().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let raw = |v: &[i32]| v.iter().flat_map(|n| (*n as u16).to_be_bytes()).collect::<Vec<_>>();
        for (bytes, text) in [
            (&[2, 0, 0, 2, 1234, 5000][..], "1234.50"), (&[0, 0, 0, 2], "0.00"), (&[1, -1, 0, 4, 5], "0.0005"), (&[3, 1, 0x4000, 2, 1, 5, 700], "-10005.07"), (&[1, 1, 0, 0, 12], "120000"), (&[1, -2, 0, 8, 12], "0.00000012"),
        ] {
            assert_eq!(numeric(&raw(bytes)).as_deref(), Some(text));
        }
    }
}
