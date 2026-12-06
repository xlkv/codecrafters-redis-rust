#![allow(unused_imports)]

pub mod models;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::set_hook;
use std::str::Utf8Error;
use crate::models::resp_message::{resp_parser, RespValue, resp_encode};

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.

    init();
}

fn init() {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                handle_connection(&mut _stream);
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(stream: &mut TcpStream) {
    let mut buffer = [0; 512];
    let mut read_byte_count = 0;
    loop {
        match stream.read(&mut buffer) {
            Ok(bytes_read) => {
                read_byte_count += bytes_read;
                if bytes_read == 0 {
                    break;
                }
                match std::str::from_utf8(&buffer[..read_byte_count]) {
                    Ok(command) => {
                        let command = resp_parser(command.as_ref());

                        let result = handle_commands(command);
                        if let Err(e) =stream.write_all(&*resp_encode(&result)) {
                            println!("TCP reply error: {}", e);
                            break;
                        }else{
                            read_byte_count = 0;
                        }
                    }
                    Err(e) => {
                        println!("command parsing error: {}", e);
                        break;
                    }
                }
            }
            Err(e) => {
                println!("read bytes error: {}", e);
                break;
            }
        }
    }
}


fn handle_commands(command: RespValue) -> RespValue {
    let response:Vec<RespValue> = Vec::new();
    match command {
        RespValue::SimpleString(value) => {

        }
        RespValue::Error(value) => {}
        RespValue::Integer(value) => {}
        RespValue::BulkString(value) => {
            match value.as_slice() {
                [command] if command.as_slice() == b"PING" => {
                    return RespValue::SimpleString(String::from("PONG"))
                }
                &_ => {}
            }
        }
        RespValue::Array(value) => {
            if let Some(value) = value {
                if let Some(first) = value.first() {
                    match first {
                        RespValue::SimpleString(value) => {
                            println!("{:?}", value);
                            match value.as_str() {
                                "PING" => {
                                    return RespValue::SimpleString(String::from("PONG"))
                                }
                                &_ => {}
                            }
                        }
                        RespValue::Error(value) => {}
                        RespValue::Integer(value) => {}
                        RespValue::BulkString(value) => {
                            match value.as_slice() {
                                [command] if command.as_slice() == b"PING" => {
                                    return RespValue::SimpleString(String::from("PONG"))
                                }
                                &_ => {}
                            }
                        }
                        RespValue::Array(value) => {}
                    }
                }
            }
        }
    }

    RespValue::Array(Some(response))
}