use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

struct Config {
    query: String,
    filename: String,
    case_sensitive: bool,
}

impl Config {
    fn new(mut args: env::Args) -> Result<Config, &'static str> {
        let case_sensitive_result = env::var("Case");
        let case_sensitive = match case_sensitive_result{
            Ok(_) => true,
            Err(_) => false,
        };        
        args.next();
        let query_option = args.next();
        let query = match query_option{
            None => return Err("Not enogh args"),
            Some(query) => query,
        };
        let filename_option = args.next();
        let filename = match filename_option{
            None => return Err("Not enogh args"),
            Some(filename) => filename,
        };
        return Ok(Config {
            query : query,
            filename : filename,
            case_sensitive: case_sensitive,
        });
    }
}

fn main() {

    let config = Config::new(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    println!("Searching for '{}' in file '{}'", config.query, config.filename);

    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), io::Error> {

    let file = File::open(&config.filename)?;
    let reader = BufReader::new(file);
    let case_sensitive = &config.case_sensitive;
    let string_to_compare :String;
    if *case_sensitive== false {  
        string_to_compare = config.query.to_lowercase();
    }
    else{
        string_to_compare = config.query;
    }
    for (index, line_result) in reader.lines().enumerate(){
        let line = line_result?;
        
        if *case_sensitive == false{
            if line.to_lowercase().contains(&string_to_compare){
                println!("{}: {}", index+1, line);
            }
        }else{
            if line.contains(&string_to_compare){
                println!("{}:{}", index+1, line);
            }
        }

    }
    
    Ok(())
}