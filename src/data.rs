use axum::extract::Query;
use axum::{Json, extract::State};
use redb::Database;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Deserialize)]
pub struct DataParams {
    // open: u64,
    closed: String,
}

pub async fn data_handler(
    State(_db): State<Arc<Database>>,
    Query(params): Query<DataParams>,
) -> Json<serde_json::Value> {
    let income = params.closed;

    Json(json!({
        "income": income,
        "coded": encode(&income).unwrap_or_default(),
        "decode": decode(&encode(&income).unwrap()),
        "check": income == decode(&encode(&income).unwrap()),
        "encode_open": encode_open("004300209005009001070060043006002087190007400050083000600000105003508690042910300"),
        "decode_open": decode_open(encode_open("004300209005009001070060043006002087190007400050083000600000105003508690042910300").unwrap()),
        "check_open": "004300209005009001070060043006002087190007400050083000600000105003508690042910300" == decode_open(encode_open("004300209005009001070060043006002087190007400050083000600000105003508690042910300").unwrap())

    }))
}

fn encode_open(open: &str) -> Result<String, &'static str> {
    // 004300209005009001070060043006002087190007400050083000600000105003508690042910300
    if open.len() != 81 {
        return Err("invalid length");
    }

    let encoded: String =
        open.as_bytes()
            .chunks(6)
            .map(|c| {
                let six_bit = c.iter().enumerate().fold(0u32, |acc, (idx, &byte)| {
                    if byte != b'0' { acc | (1 << idx) } else { acc }
                });

                let ascii_code = match six_bit {
                    0 => 33,
                    1..=3 => 34 + six_bit,
                    4..=23 => 36 + six_bit,
                    _ => 39 + six_bit,
                };

                char::from_u32(ascii_code).unwrap()
            })
            .collect();

    Ok(encoded)
}

fn decode_open(encoded: String) -> String {
    let bytes = encoded.as_bytes();

    let mut board = vec![b'0'; 81];

    for (idx, &b) in bytes.iter().enumerate() {
        let code = b as u32;

        let corrected = match code {
            33 => 0,
            35..=37 => code - 34,
            40..=59 => code - 36,
            _ => code - 39,
        };

        for bit_idx in 0..6 {
            let cell = idx * 6 + bit_idx;

            if cell < 81 {
                if corrected & (1 << bit_idx) != 0 {
                    board[cell] = b'1';
                }
            }
        }
    }

    String::from_utf8(board).unwrap()
}

fn encode(closed: &str) -> Result<String, &'static str> {
    if closed.len() != 81 {
        return Err("invalid length");
    }

    let bytes = closed.as_bytes();

    let mut encoded: String = bytes[..80]
        .chunks(2)
        .filter_map(|c| {
            let corrected = (c[0] - b'0') as u32 * 9 + (c[1] - b'0') as u32 - 10;
            char::from_u32(match corrected {
                0 => 33,
                1..=3 => 34 + corrected,
                4..=23 => 36 + corrected,
                24..=52 => 39 + corrected,
                53..=55 => 40 + corrected,
                _ => 41 + corrected,
            })
        })
        .collect();

    encoded.push(bytes[80] as char);

    Ok(encoded)
}

fn decode(encoded: &str) -> String {
    let bytes = encoded.as_bytes();

    let mut decoded = String::with_capacity(81);

    for &b in &bytes[..bytes.len() - 1] {
        let code = b as u32;
        let corrected = match code {
            33 => 0,
            34..=37 => code - 34,
            40..=59 => code - 36,
            63..=91 => code - 39,
            93..=95 => code - 40,
            _ => code - 41,
        };

        let tens = corrected / 9 + 1;
        let ones = corrected % 9 + 1;
        decoded.push((b'0' + tens as u8) as char);
        decoded.push((b'0' + ones as u8) as char);
    }

    decoded.push(*bytes.last().unwrap() as char);

    decoded
}
