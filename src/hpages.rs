use std::fs;

/// Returns the size of one single hugepage, assumes that the size reported by the kernel is in kB
pub fn get_hugepage_size() -> u64 {
    let meminfo =
        fs::read_to_string("/proc/meminfo").expect("Unable to open /proc/meminfo for reading!");

    for line in meminfo.lines() {
        if line.starts_with("Hugepagesize:") {
            let parts: Vec<&str> = line.split_whitespace().collect();

            if let [_, size_str, ..] = parts.as_slice()
                && let Ok(size_kb) = size_str.parse::<u64>()
            {
                return size_kb * 1024;
            }
        }
    }

    panic!("Could not find or parse Hugepagesize in /proc/meminfo")
}
