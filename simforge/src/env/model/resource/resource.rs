pub trait Resource {}

pub trait TextureResource: Resource {}

pub trait MeshResource: Resource {}

// TODO: Consider moving directly under Resource
pub trait ResourceDescriptor {
    fn keywords(&self) -> Vec<String>;
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn version(&self) -> String;
}
