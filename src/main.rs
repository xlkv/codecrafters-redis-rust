#![allow(unused_imports)]

pub mod models;

use std::io::{Read, Write};
use std::panic::set_hook;
use std::str::Utf8Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use crate::models::resp_message::{resp_parser, RespValue, resp_encode};

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.

    init();
}

#[tokio::main]
async fn init() {
    println!("Logs from your program will appear here!");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:6379")
        .await
        .unwrap();

    loop {

        let (stream,_) = listener.accept().await.unwrap();

        tokio::spawn(async {
            handle_connection(stream).await;
        });

    }
}

async  fn handle_connection(mut stream:  TcpStream) {
    let mut buffer = [0; 512];
    let mut read_byte_count = 0;
    loop {

        match stream.read(&mut buffer).await {
            Ok(bytes_read) => {
                read_byte_count += bytes_read;
                if bytes_read == 0 {
                    break;
                }
                match std::str::from_utf8(&buffer[..read_byte_count]) {
                    Ok(command) => {
                        let command = resp_parser(command.as_ref());

                        let result = handle_commands(command);
                        if let Err(e) =stream.write_all(&*resp_encode(&result)).await {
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
        RespValue::Array(args) => {
            if let Some(args) = args {
                if let Some(first) = args.first() {
                    match first {
                        RespValue::SimpleString(value) => {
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
                                [command] if command.as_slice() == b"ECHO" => {
                                    if let Some(msg) = args.get(1) {
                                        return msg.clone()
                                    }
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