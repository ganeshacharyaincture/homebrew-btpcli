pub fn format_bytes(mb: i32) -> String {
    if mb >= 1024 {
        format!("{:.1} GB", mb as f64 / 1024.0)
    } else {
        format!("{} MB", mb)
    }
}

pub fn format_instances(current: i32, desired: i32) -> String {
    format!("{}/{}", current, desired)
}
