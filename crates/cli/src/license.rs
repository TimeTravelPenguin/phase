use std::env::{self, VarError};

use symbolica::license::LicenseManager;

const VARIABLE: &str = "SYMBOLICA_LICENSE";

/// Symbolica accepts only one key per process. Resolve the source before activation.
pub fn configure(argument: Option<String>, required: bool) -> Result<(), String> {
    if let Some(key) = argument {
        return activate(&key, "--license");
    }

    match env::var(VARIABLE) {
        Ok(key) => return activate(&key, VARIABLE),
        Err(VarError::NotPresent) => {}
        Err(VarError::NotUnicode(_)) => return Err(format!("{VARIABLE} must be valid Unicode")),
    }

    if let Some(key) = dotenv_key()? {
        return activate(&key, ".env");
    }

    if required {
        return Err(format!(
            "no Symbolica license configured (restricted mode). Set {VARIABLE} in the environment or .env, or pass --license <KEY>."
        ));
    }

    Ok(())
}

fn dotenv_key() -> Result<Option<String>, String> {
    // Read only the license without changing the process environment.
    let entries = match dotenvy::from_path_iter(".env") {
        Ok(entries) => entries,
        Err(error) if error.not_found() => return Ok(None),
        Err(error) => return Err(format!("could not open .env: {error}")),
    };

    for entry in entries {
        // dotenvy's parse errors include the entire line, which may contain secrets.
        let (name, value) = entry.map_err(|_| "could not read or parse .env")?;

        if name == VARIABLE {
            return Ok(Some(value));
        }
    }

    Ok(None)
}

fn activate(key: &str, source: &str) -> Result<(), String> {
    let key = key.trim();

    if key.is_empty() {
        return Err(format!("the Symbolica license key from {source} is empty"));
    }

    LicenseManager::set_license_key(key).map_err(|error| {
        let reason = error.replace(key, "[redacted]");
        format!("could not activate the Symbolica license from {source}: {reason}")
    })
}
