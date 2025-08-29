// pub const L2: &str = "\r\n\r\n";
// statuses

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Method {
	GET,
	HEAD,
	// mental illness vvv
	POST,
	DELETE,
	PUT,
	OPTION,
	PATCH,
	Unknown,
}

impl Method {
	pub fn new(req: &str) -> Self {
		let s = req.split(' ').next().unwrap();
		match s {
			"GET" => Method::GET,
			"HEAD" => Method::HEAD,
			"POST" => Method::POST,
			"DELETE" => Method::DELETE,
			"PUT" => Method::PUT,
			"OPTION" => Method::OPTION,
			"PATCH" => Method::PATCH,
			_ => Method::Unknown
		}
	}

	pub fn str(&self) -> &str {
		match &self {
			Method::GET => "GET",
			Method::HEAD => "HEAD",
			Method::POST => "POST",
			Method::DELETE => "DELETE",
			Method::PUT => "PUT",
			Method::OPTION => "OPTION",
			Method::PATCH => "PATCH",
			Method::Unknown => "Unknown"
		}
	}

	pub fn is_get(&self) -> bool {
		matches!(*self, Method::GET)
	}

	pub fn is_post(&self) -> bool {
		matches!(*self, Method::POST)
	}
}

impl fmt::Display for Method {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{}", self.str())
	}
}
