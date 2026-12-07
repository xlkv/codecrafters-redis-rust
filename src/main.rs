#![allow(unused_imports)]

pub mod models;
pub mod app;

use std::io::{Read, Write};
use std::panic::set_hook;
use std::str::Utf8Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use crate::app::app::App;
use crate::models::resp_message::{resp_parser, RespValue, resp_encode};

fn main() {
    let mut app = App::new();
    app.init();
}


