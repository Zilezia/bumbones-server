
#[derive(Debug)]
pub enum Status {
					// 2xx
	OK, 			// 200
	Created, 		// 201
	Accepted, 		// 202
					// 4xx
	NotFound,		// 404
					// 5xx
	NotImplemented	// 501
}

use super::*;

impl Status {
	pub fn new(s: &str) -> Self {
		match s {
			"OK" => Status::OK,
			_ => Status::NotImplemented
		}
	}
	
	pub fn response(&self) -> String {
		format!("{} {} {} {}", HTTP, self.code(), self.literal(), L2)
	}
	
    pub fn code(&self) -> &i16 {
        match *self {
            Status::OK => &200,
            Status::Created => &201,
            Status::Accepted => &202,
            Status::NotFound => &404,
            _ => &501
        }
    }

    pub fn literal(&self) -> &str {
    	match *self {
        	Status::OK => "OK",
            Status::Created => "Create",
            Status::Accepted => "Accepted",
            Status::NotFound => "Not Found",
       		_ => "Not Implemented"
        }
    }
    
}
