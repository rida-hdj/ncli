use std::fs;

pub fn os_authenticator() -> bool {
    let data = fs::read_to_string("/etc/os-release").unwrap();
    if data.contains("nixos") {
        return true;
    } else {
        return false;
    }
}
