#![feature(str_split_whitespace_remainder)] // this feature is bummy might not use it later

// this is very nice
use std::thread;
use std::fs::{ read, read_to_string };
use std::str::from_utf8;
use std::io::{ Read, Write };
use std::net::{ TcpListener, TcpStream };
use std::time::{ SystemTime, UNIX_EPOCH };

const DEBUG: bool = false; // yaaeah
// maybe actually default to 1.1 but recommend 2.0?, and anything below will be 426'd
// everything is defaulted to 1.1 but responses are recommended to use 2.0
const REQ_HTTP: &str = "HTTP/1.1";
const _RES_HTTP: &str = "HTTP/1.1";
// 2xx
const OK: &[u8] = "HTTP/1.1 200 OK\n".as_bytes();
// 4xx
const NOT_ACCEPTABLE: &[u8] = "HTTP/1.1 406 Not Acceptable\n".as_bytes();
const LENGTH_REQUIRED: &[u8] = "HTTP/1.1 411 Length Required\n".as_bytes();
const TEAPOT: &[u8] = "HTTP/1.1 418 I'm a teapot\n".as_bytes();
const UPGRADE_REQUIRED: &[u8] = "HTTP/1.1 426 Upgrade Required\n".as_bytes();

// Headers
const CACHE_ONTROL: &[u8] = "Cache-control: no-cache\n".as_bytes(); // const CACHE_ONTROL: &[u8] = "Cache-control: max-age=180, public\n".as_bytes();
const _CONTENT_LENGTH: &[u8] = "Content-Length: 10000\n".as_bytes();

const L2: &[u8] = "\r\n".as_bytes();

//////////////////////////////////////////////////////////////////////
// page/path/filename
fn home() -> std::io::Result<Vec<u8>> {
	let css = read_to_string("public/styles.css")?;
	// let b = read("public/styles.css")?;
	// let css = from_utf8(&b).unwrap();
	let dom = format!("<!DOCTYPE html>
	<head>
		<style>{css}</style>
	</head>
	<body>
		<h1>Home</h1>
	</body>
</html>");
	let res = dom.as_bytes().into();
	Ok(res)
}

fn not_found() -> std::io::Result<Vec<u8>> {
	let b = "<h1>Not Found</h1>".as_bytes().into();
	Ok(b)
}

fn file(path: &str) -> std::io::Result<Vec<u8>> {
	let p = &format!("public{path}");
	let b = read(p)?;
	Ok(b)
}
//////////////////////////////////////////////////////////////////////



//////////////////////////////////////////////////////////////////////

// fn header_split(headers: &str, line: u8) -> Result<String, Box<dyn std::error::Error + 'static>> {
// 	let mut r = headers.lines();
// 	let mut l = String::new();
// 	for _ in 0..line {
// 		l = r.next().unwrap().to_string();
// 	}
// 	
// 	Ok(l)
// }

fn get_header(request: Vec<&str>, header_name: &str) -> Option<String> {
	for line in request {
		if line.starts_with(header_name) {
			let strip = format!("{header_name}: ");
			let r = line.strip_prefix(&strip).unwrap().to_string();
			return Some(r);
		}
	}
	None
}

fn sres(status: &[u8]) -> std::io::Result<Vec<u8>> {
	let s = [status,L2].concat();
	Ok(s)
}

//////////////////////////////////////////////////////////////////////
// Client handler resulting back with a response based on request headers
fn handle_client(mut s: TcpStream) -> std::io::Result<()> {
    let mut buff = [0; 1048]; // will have to create the buffer nicer for like file transfers
    let _ = s.read(&mut buff)?;
    let time_start = SystemTime::now();
    let since_the_epoch = time_start.duration_since(UNIX_EPOCH).expect("Time went backwards");

	let peer = s.peer_addr()?; // the persons address and port that connected to the stream

	// gotta split off the header bytes to just get and extract the file?
	// if buff.starts_with(b"POST /") {
	// 	println!("{buff:?}");
	// }
	
	// TODO when file binaries are sent then it really really doesnt like that
	// so a get checker needs to happen prior that?
	let req = from_utf8(&buff).expect("Unable to convert request buffer bytes into valid UTF8 str");
	let lines: Vec<&str> = req.lines().collect();
	// let top_header: Result<> = if buff.starts_with(b"GET / HTTP/1.1") {"GET / HTTP/1.1"};
	// let top_header = header_split(req, 1).unwrap(); // --> GET / HTTP/3
	let top_header = lines[0];
	let head = top_header.split(' ').collect::<Vec<&str>>(); 
	
	let method = head[0];
	let path = head[1];
	let http = head[2];

	if http != REQ_HTTP {
		let r = &[UPGRADE_REQUIRED,L2,"HTTP Upgrade Required".as_bytes(),L2].concat();
		let _ = s.write(r)?;
		return Ok(());
	}

	// idk where to put these things somewhere, could also loop this because well, 1 2 3 4...
	let host = get_header(lines.clone(), "Host");
	let user_agent = get_header(lines.clone(), "User-Agent");
	let accept = get_header(lines.clone(), "Accept");
	if DEBUG {
		println!("Peer: {peer}\n");
		println!("Time took: {since_the_epoch:?}\n");
		println!("{http}");
		if host.is_some() {
			println!("Host: {}", host.unwrap());
		}
		if user_agent.is_some() {
			println!("User-Agent: {}", user_agent.unwrap());
		}
		if accept.is_some() {
			println!("Accept: {}", accept.unwrap());
		}
	}
	// let http_v = req[2]; // useless because 2 or 3 will be used always (only 3)
	
    if method == "GET" {
    	// maybe parse through if its not a file, ie .ico or .css then dont 
    	let body = match path {
    		"/" => home()?,
    		"/fonts/Lato/Lato-Regular.ttf" |
    		"/favicon.ico" => file(path)?,
    		_ => not_found()?,
    	};
    	println!("\n{req}");
    	let res: &[u8] = &[
    		OK, // 200
    		CACHE_ONTROL, // no-cache
    		L2, // literally "\r\n\r\n" for it to know its the actual visible data sent
    		&body // html dom
   		].concat();
    	let _ = s.write(res)?;
   	} else if method == "POST" {
   		let content_type = get_header(lines.clone(), "Content-Type");
   		let content_length = get_header(lines.clone(), "Content-Length");

		// trim out all the headers to get the data sent
		let headers_end = req.find("\r\n\r\n").unwrap();
		let data = req[headers_end..].trim().trim_matches(char::from(0));

		// Check if there is any actual data sent so that then we can make sure of the headers
		if data.chars().count() > 0 {
	   		// Content type and length will be needed for sending data, why wouldn't you even send that either way?
	   		if content_type.is_none() {
	   			// 406 Not Acceptable
	   			let _ = s.write(&sres(NOT_ACCEPTABLE)?)?;
	   			return Ok(());
	   		} else if content_length.is_none() {
	   			// 411 Length Required
	   			let _ = s.write(&sres(LENGTH_REQUIRED)?)?;
	   			return Ok(());
	   		}

	   		// Make a parser which checks what Content-Type has been sent and then depending on that
	   		// then clean the data to be nicely shown
	   		// and of course if its a silly way to "inject" something then ofc accept it in
	   		// but have a response message maybe for funs
	   		
			// println!("Content-Type: {}", content_type.unwrap());
			println!("Data sent:\n{data}");
		}
   		
   		let _ = s.write(&sres(OK)?)?;
    } else {
    	// let res = "Not implemented method";
    	let _ = s.write(&sres(TEAPOT)?)?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
	let h = "0.0.0.0:8080";
    let listener = TcpListener::bind(h)?;
    println!("\nServer running on http://{h}\n");

    for stream in listener.incoming() {
    	// async this maybe
    	thread::spawn(|| handle_client(stream.unwrap()));
    }
    Ok(())
}

