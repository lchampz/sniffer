use std::{env, net::{IpAddr, TcpStream}, io::{self, Write}, sync::mpsc::{Sender, channel}, thread};

struct Args {
    ip: IpAddr,
    threads: u16
}

const MAX: u16 = 65535;

impl Args {
    fn new(args: &[String]) -> Result<Args, &'static str> {
        let mut args_iter = args.iter().skip(1);

        let first_arg = args_iter.next().ok_or("not enough arguments")?;

        if let Ok(ip) = first_arg.parse::<IpAddr>() {
            if args_iter.next().is_some() {
                return Err("too many arguments");
            }
            return Ok(Args { ip, threads: 4 });
        }

        let flag = first_arg;
        match flag.as_str() {
            "-h" | "--help" => {
                if args_iter.next().is_some() {
                    return Err("too many arguments for help flag");
                }
                println!("Usage: sniff.exe -t threads IP or sniff.exe -h for help");
                return Ok(Args { ip: IpAddr::V4(0u32.into()), threads: 4 });
            }
            "-t" | "--threads" => {
                let threads_str = args_iter.next().ok_or("missing thread count")?;
                let threads = threads_str.parse::<u16>().map_err(|_| "invalid thread count")?;
                if threads <= 0 {
                    return Err("thread count must be positive");
                }

                let ip_str = args_iter.next().ok_or("missing IP address")?;
                let ip = ip_str.parse::<IpAddr>().map_err(|_| "invalid IP address")?;

                if args_iter.next().is_some() {
                    return Err("too many arguments");
                }

                Ok(Args { ip, threads })
            }
            _ => Err("invalid syntax")
        }
    }
}

fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port: u16 = start_port + 1;
    loop {
        match TcpStream::connect((addr, port)) {
            Ok(_) => {
                print!(".");
                io::stdout().flush().unwrap();
                tx.send(port).unwrap();
            }
            Err(_) => {}
        }

        if (MAX - port) <= num_threads {
            break;
        }
        port += num_threads;

    }
}

fn main() {
    let string_args: Vec<String> = env::args().collect();
    let program = string_args[0].clone();
    let parsed_args = Args::new(&string_args);
    if parsed_args.is_err() {
        eprintln!("{}: {}", program, parsed_args.err().unwrap());
        std::process::exit(0);
    }
    let args = parsed_args.unwrap();
    let threads = args.threads;
    let ip = args.ip;

    let (tx, rx) = channel();

    for i in 0..threads {
        let tx = tx.clone();
        thread::spawn(move || {
            scan(tx, i, ip, threads);
        });
    }
    let mut out = vec![];
    drop(tx);
    for p in rx {
        out.push(p);
    }
    println!();
    out.sort();
    for v in out {
        println!("{} is open", v);
    }
}


//usage
// sniff.exe -h -> helper
// sniff.exe -t {threads} {IP}
// sniff.exe {IP}