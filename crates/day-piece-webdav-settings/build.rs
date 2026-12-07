// SPDX-License-Identifier: MPL-2.0
fn main() {
    // Advertise the optional UI to applications that also support older published components.
    println!("cargo::metadata=activity_api=2");
}
