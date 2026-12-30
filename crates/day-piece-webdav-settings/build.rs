// SPDX-License-Identifier: MPL-2.0
fn main() {
    day_build::generate_piece_vectors().expect("generate vector accessors");
    // Advertise the optional UI to applications that also support older published components.
    println!("cargo::metadata=account_section=1");
    println!("cargo::metadata=activity_api=2");
    println!("cargo::metadata=activity_actions=1");
    println!("cargo::metadata=manual_networks=1");
    println!("cargo::metadata=network_section=1");
}
