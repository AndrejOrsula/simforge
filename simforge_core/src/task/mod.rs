use crate::Result;

pub trait Task {
    fn build(&self) -> Result<()>;
}
