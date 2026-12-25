use std::env;
use std::process::Command;


fn main() {
    let port = match env::args().nth(1) {
        Some(p)=>p,
        None=>{
            println!("usage: portwho <port>");
            return;
        } 
    };

   let port: u16 = match port.parse() {
    Ok(n) => n,
    Err(_) => {
        println!("not a valid port: {port}");
        return;
    }
};
}
