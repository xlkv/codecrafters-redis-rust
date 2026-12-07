
#[derive(Debug,Clone)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<Vec<u8>>),
    Array(Option<Vec<RespValue>>),
}

pub fn resp_parser(data: &[u8]) -> RespValue {
    match parse_resp(data) {
        Ok((value, _)) => value,
        Err(err) => RespValue::Error(err),
    }
}

fn parse_resp(data: &[u8]) -> Result<(RespValue, usize), String> {
    if data.is_empty() {
        return Err("Empty command".into());
    }

    match data[0] {
        b'+' => {
            let (line, consumed) = read_line(data)?;

            let value = String::from_utf8_lossy(line).to_string();

            Ok((RespValue::SimpleString(value), consumed))
        }

        b'-' => {
            let (line, consumed) = read_line(data)?;

            let value = String::from_utf8_lossy(line).to_string();

            Ok((RespValue::Error(value), consumed))
        }

        b':' => {
            let (line, consumed) = read_line(data)?;

            let value = std::str::from_utf8(line)
                .map_err(|_| "Invalid integer encoding")?
                .parse::<i64>()
                .map_err(|_| "Invalid integer")?;

            Ok((RespValue::Integer(value), consumed))
        }

        b'$' => {
            let (line, header_size) = read_line(data)?;

            let len = std::str::from_utf8(line)
                .map_err(|_| "Invalid bulk length")?
                .parse::<isize>()
                .map_err(|_| "Invalid bulk length")?;

            // Null Bulk String
            if len == -1 {
                return Ok((RespValue::BulkString(None), header_size));
            }

            if len < -1 {
                return Err("Invalid bulk length".into());
            }

            let len = len as usize;

            let end = header_size
                .checked_add(len)
                .ok_or("Bulk string length overflow")?;

            let frame_end = end
                .checked_add(2)
                .ok_or("Bulk string length overflow")?;

            let value = data.get(header_size..end)
                .ok_or("Incomplete bulk string")?;

            let terminator = data.get(end..frame_end)
                .ok_or("Missing bulk string terminator")?;

            if terminator != b"\r\n" {
                return Err("Invalid bulk string terminator".into());
            }

            Ok((
                RespValue::BulkString(Some(value.to_vec())),
                frame_end
            ))
        }

        b'*' => {
            let (line, header_size) = read_line(data)?;

            let len = std::str::from_utf8(line)
                .map_err(|_| "Invalid array length")?
                .parse::<isize>()
                .map_err(|_| "Invalid array length")?;

            // Null Array
            if len == -1 {
                return Ok((RespValue::Array(None), header_size));
            }

            if len < -1 {
                return Err("Invalid array length".into());
            }

            let len = len as usize;

            let mut response = Vec::with_capacity(len);
            let mut cursor = header_size;

            for _ in 0..len {
                let remaining = data.get(cursor..)
                    .ok_or("Invalid array position")?;

                let (value, consumed) = parse_resp(remaining)?;

                response.push(value);

                cursor = cursor.checked_add(consumed)
                    .ok_or("Array position overflow")?;
            }

            Ok((RespValue::Array(Some(response)), cursor))
        }

        _ => Err("Unknown RESP type".into()),
    }
}

fn read_line(data: &[u8]) -> Result<(&[u8], usize), String> {
    let pos = data.windows(2)
        .position(|x| x == b"\r\n")
        .ok_or("Unfinished command")?;

    let line = &data[1..pos];

    Ok((line, pos + 2))
}


pub fn resp_encode(value: &RespValue) -> Vec<u8> {
    let mut output = Vec::new();

    match value {
        RespValue::SimpleString(value) => {
            output.push(b'+');
            output.extend_from_slice(value.as_bytes());
            output.extend_from_slice(b"\r\n");
        }

        RespValue::Error(value) => {
            output.push(b'-');
            output.extend_from_slice(value.as_bytes());
            output.extend_from_slice(b"\r\n");
        }

        RespValue::Integer(value) => {
            output.push(b':');
            output.extend_from_slice(value.to_string().as_bytes());
            output.extend_from_slice(b"\r\n");
        }

        RespValue::BulkString(value) => {
            match value {
                Some(value) => {
                    output.push(b'$');
                    output.extend_from_slice(value.len().to_string().as_bytes());
                    output.extend_from_slice(b"\r\n");

                    output.extend_from_slice(value);
                    output.extend_from_slice(b"\r\n");
                }

                None => {
                    output.extend_from_slice(b"$-1\r\n");
                }
            }
        }

        RespValue::Array(value) => {
            match value {
                Some(values) => {
                    output.push(b'*');
                    output.extend_from_slice(values.len().to_string().as_bytes());
                    output.extend_from_slice(b"\r\n");

                    for item in values {
                        output.extend_from_slice(&resp_encode(item));
                    }
                }

                None => {
                    output.extend_from_slice(b"*-1\r\n");
                }
            }
        }
    }

    output
}

