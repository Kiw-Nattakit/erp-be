//! Generate a PBKDF2 hash for the `users.password_hash` column.
//!
//! ```bash
//! cargo run --bin hash-password -- 'MyStrongPassword'
//! cargo run --bin hash-password -- --allow-weak 'devdemo'   # seeding only
//! ```
//!
//! Use the output when seeding/rotating users:
//!
//! ```sql
//! UPDATE users SET password_hash = '<hash>' WHERE username = 'admin';
//! ```

use std::env;

fn main() {
    let mut args = env::args().skip(1);
    let mut allow_weak = false;
    let mut password: Option<String> = None;

    for arg in args.by_ref() {
        match arg.as_str() {
            "--allow-weak" => allow_weak = true,
            "-h" | "--help" => {
                eprintln!("usage: hash-password [--allow-weak] <password>");
                std::process::exit(2);
            }
            other => password = Some(other.to_string()),
        }
    }

    let Some(password) = password else {
        eprintln!("usage: hash-password [--allow-weak] <password>");
        std::process::exit(2);
    };

    let result = if allow_weak {
        eprintln!("warning: --allow-weak bypasses the minimum length check (dev seeding only)");
        common::password::hash_password_allow_weak(&password)
    } else {
        common::password::hash_password(&password)
    };

    match result {
        Ok(hash) => println!("{hash}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
