fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("resources/definition.proto")?;
    Ok(())
}
