use std::{
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Write},
};

#[derive(clap::ValueEnum, Clone)]
pub enum ThpMode {
    Always,
    Madvise,
    Never,
}

impl ThpMode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Madvise => "madvise",
            Self::Never => "never",
        }
    }
}

/// Returns the size of one single hugepage, assumes that the size reported by the kernel is in kB
pub fn get_hugepage_size() -> Result<u64, io::Error> {
    let meminfo = fs::read_to_string("/proc/meminfo")?;

    for line in meminfo.lines() {
        if line.starts_with("Hugepagesize:") {
            let parts: Vec<&str> = line.split_whitespace().collect();

            if let [_, size_str, unit_str] = parts.as_slice() {
                // this may never even happen but just to be sure...
                if *unit_str != "kB" {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("Hugepagesize reported in unexpected unit: {}", unit_str),
                    ));
                }

                let size_kb = size_str
                    .parse::<u64>()
                    .map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;

                return Ok(size_kb * 1024);
            }
        }
    }

    Err(io::Error::new(
        ErrorKind::NotFound,
        "Could not find 'Hugepagesize' entry in /proc/meminfo",
    ))
}

/// Writes the numbers of hugepages to /proc/sys/vm/nr_hugepages
///
/// Returns Ok(()) on success, or an io::Error if writing fails.
pub fn set_hugepages(count: u64) -> Result<(), io::Error> {
    let mut nr_hugepages_file = file_writer("/proc/sys/vm/nr_hugepages")?;
    let count_string = count.to_string();

    nr_hugepages_file.write_all(count_string.as_bytes())?;
    nr_hugepages_file.flush()?;

    Ok(())
}

/// Sets the Transparent Hugepages mode per size, uses the result of get_hugepage_size() as the
/// default.
///
/// TODO: Implement better error handling
pub fn set_thp_mode(size: u64, mode: &ThpMode) -> Result<(), io::Error> {
    let mut file = file_writer(
        format!(
            "/sys/kernel/mm/transparent_hugepage/hugepages-{}kB/enabled",
            size / 1024
        )
        .as_str(),
    )?;

    file.write_all(mode.as_str().as_bytes())?;

    Ok(())
}

pub fn get_thp_mode(size: u64) -> Result<String, io::Error> {
    let path = format!(
        "/sys/kernel/mm/transparent_hugepage/hugepages-{}kB/enabled",
        size / 1024
    );

    let thpmode = fs::read_to_string(&path)?;

    Ok(thpmode
        .split_whitespace()
        .find(|&part| part.starts_with('[') && part.ends_with(']'))
        .map(|part| part[1..part.len() - 1].to_string())
        .unwrap_or_else(|| "unknown".to_string()))
}

fn file_writer(path: &str) -> Result<File, io::Error> {
    OpenOptions::new().write(true).truncate(true).open(path)
}
