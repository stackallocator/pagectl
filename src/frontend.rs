use crate::hpages;

pub fn print_single_hugepage_size() {
    println!(
        "Hugepagesize: {} KB",
        hpages::get_hugepage_size().unwrap() / 1024
    )
}
