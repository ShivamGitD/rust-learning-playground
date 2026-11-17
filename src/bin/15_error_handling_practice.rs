// PRACTICE TEST: Handle the Result enum safely.

// The `parse` method takes a string and tries to convert it into another type (like an IP Address).
// Since parsing can fail (e.g., "hello" is not a valid IP), it returns a Result<T, E>.
use std::net::IpAddr;
// use std::net::Ipv4Addr for unwrapped_ip

fn main() {
    let valid_ip_string = "127.0.0.1";
    let invalid_ip_string = "not.an.ip.address";

    // Task 1: Safely parse the INVALID string using a `match` block.
    // The parse function returns a Result<IpAddr, AddrParseError>.
    let parsed_result: Result<IpAddr, _> = invalid_ip_string.parse();

    // <--- FIX THIS: Write a match block for `parsed_result`
    // If Ok(ip), print "Parsed IP: {}"
    // If Err(e), print "Failed to parse IP: {}"
    match parsed_result {
        Ok(ip) => println!("Parsed IP: {}", ip),
        Err(e) => println!("Failed to parse IP: {}", e),
    }

    // Task 2: Use the `.expect()` shortcut on the VALID string.
    // We are 100% sure "127.0.0.1" is valid, so we want to just grab the IP directly,
    // but we want a custom panic message just in case the universe breaks.

    // let unwrapped_ip = valid_ip_string.parse(). <--- FIX THIS (Use .expect("..."))

    // 1. Lengthy way
    // unwrap_or is a safe method on Option and Result types
    // that extracts the contained value or returns a specified fallback value
    // instead of panicking.(In this ipv4 -0.0.0.0 will be returned)
    // let unwrapped_ip = valid_ip_string
    //     .parse()
    //     .unwrap_or(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)));

    // 2.1 type annotation on a variable
    let unwrapped_ip: IpAddr = valid_ip_string.parse().expect("Critical Failure");

    // 2.2 The "Turbofish" syntax on the method
    // let unwrapped_ip = valid_ip_string.parse::<IpAddr>().expect("Critical Failure");

    println!("Safely unwrapped IP: {}", unwrapped_ip);
}
