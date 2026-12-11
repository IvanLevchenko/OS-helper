use std::env;
use sysinfo::{System};

const VERSION: &str = "1.0";
const HELP: &str = "--help";
const KILL: &str = "kill";

fn help() {
	println!(
		"\
OS Helper, version: {VERSION}.

USAGE
helper <command> <args>

COMMANDS
kill <port>    Kills a running process on port.
		"
	);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let args: Vec<String> = env::args().collect();
	let mut port: u16 = 0; 
	
	if args.len() <= 1 {
		help();
		return Ok(());
	}

	let command = args[1].clone();

	if command == HELP {
		help();
		return Ok(());
	} else if command == KILL {
		for i in 0..args.len() {
			if i == 1 {
				port = args[i].trim().parse::<u16>()?;
			}
		}
	
		if port == 0 {
			return Err(Box::from("No port specified"));
		}
	
		let system = System::new_all()?;
	
		if let Ok(listeners) = listeners::get_all() {
			for l in listeners {
				if l.socket.port() == port {
					for (pid, process) in system.processes() {
						if pid.as_u32() == l.process.pid {
							process.kill();
							break;
						}
					}			
	
					break;
				}
			}
		}
	} else {
		return Err(Box::from("No command specified. Run --help"));
	}

	println!("Done");

	Ok(())	
}
