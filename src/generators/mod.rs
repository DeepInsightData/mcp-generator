pub mod rust;

use anyhow::Result;
use std::path::Path;

pub trait Generator {
    fn generate(&self, output_dir: &Path) -> Result<()>;
}
