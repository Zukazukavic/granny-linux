fn main() {
    // The launcher follows the Material Design 3 guidelines, therefore the
    // matching widget style is selected for the compiler.
    let config = slint_build::CompilerConfiguration::new().with_style("material".into());
    slint_build::compile_with_config("ui/app.slint", config)
        .expect("failed to compile ui/app.slint");
    println!("cargo:rerun-if-changed=ui");
}
