use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use crate::models::resp_message::{resp_encode, resp_parser, RespValue};

type Storage = Arc<RwLock<HashMap<String,String>>>;

pub struct App {
    storage: Storage
}

impl App {

    pub fn new() -> Self {
        App { storage: Arc::new(RwLock::new(HashMap::new())) }
    }

    pub fn from_storage(storage: Storage) -> Self {
        App { storage }
    }

    #[tokio::main]
    pub async fn init(&mut self) {
        println!("Logs from your program will appear here!");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:6379")
            .await
            .unwrap();

        loop {

            let (stream,_) = listener.accept().await.unwrap();

            let storage = Arc::clone(&self.storage);


            tokio::spawn(async {
                let mut app = App::from_storage(storage);
                app.handle_connection(stream).await;
            });

        }
    }

    pub async fn handle_connection(&mut self, mut stream:  TcpStream) {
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

                            let result = self.handle_commands(command);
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

    pub fn handle_commands(&mut self, command: RespValue) -> RespValue {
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
                                    [command] if command.as_slice() == b"SET" => {

                                        if let (Some(RespValue::BulkString(Some(key))),
                                            Some(RespValue::BulkString(Some(value)))) =
                                            (args.get(1), args.get(2))
                                        {
                                            let key = String::from_utf8_lossy(key);
                                            let value = String::from_utf8_lossy(value);

                                            self.storage.write().unwrap().insert(
                                                key.to_string(),
                                                value.to_string(),
                                            );
                                            return RespValue::SimpleString(String::from("OK"))
                                        }
                                    }
                                    [command] if command.as_slice() == b"GET" => {
                                        if let Some(RespValue::BulkString(Some(key))) = args.get(1) {
                                            let key = String::from_utf8_lossy(key);
                                            if let Some(value) =  self.storage.read().unwrap().get(&key.to_string()) {
                                                return RespValue::BulkString(
                                                    Some(Vec::from(value.as_str()))
                                                )
                                            }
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

}