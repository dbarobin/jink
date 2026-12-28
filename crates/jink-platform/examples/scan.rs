//! Prints what Jink sees on this machine. Read-only.
fn main() {
    let platform = jink_platform::native();
    let start = std::time::Instant::now();
    let browsers = platform.list_browsers();
    println!("scanned in {:?}", start.elapsed());
    for b in &browsers {
        let icon = platform.icon(b).map_or(0, |i| i.len());
        println!("{} {:?} profiles={} icon={}B", b.name, b.browser, b.profiles.len(), icon);
    }
    println!("default: {:?}", platform.current_default(&browsers));
    println!("running apps: {}", platform.list_running_apps().len());
}
