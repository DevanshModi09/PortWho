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
let output = Command::new("lsof")
    .arg("-i")
    .arg(format!(":{port}"))
    .output()
    .expect("could not run lsof");
if output.stdout.is_empty() {
    println!("nothing is running on port {port}");
} else {
    let text = String::from_utf8_lossy(&output.stdout);
    println!("{text}");
}
}
