fn main() {
    println!(r#"cargo::rustc-check-cfg=cfg(target_machine, values("ibm_pc"))"#);
}