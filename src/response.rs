
// use std::thread;
use std::str::from_utf8;
use std::io::Write;
use std::net::{ TcpListener, TcpStream };
use std::time::Duration;

// use crate::status::*;
use crate::method::*;

pub struct Response {
	pub status: Status,
	pub time: Duration,
}

impl Request {
	pub fn new(buff: &[u8]) -> Self {
		let req = from_utf8(&buff).unwrap().lines().next().unwrap().to_string();
		println!("{req}");
		let method = Method::new(&req);

		Request {
			req,
			method,
		}
	}

	pub fn get(mut stream: TcpStream) {
		let res = "<h1>Title</h1>";
		let _ = stream.write(res.as_bytes()).unwrap();
	}

	pub fn post() {
		
	}

	pub fn head() {
		
	}
}

