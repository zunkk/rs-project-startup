use std::{error::Error, path::Path};

use vergen_gitcl::{Emitter, Gitcl};

fn main() -> Result<(), Box<dyn Error>> {
    // A packed branch can gain a new loose ref without updating HEAD.
    if Path::new(".git/packed-refs").is_file() {
        println!("cargo::rerun-if-changed=.git/packed-refs");
        if Path::new(".git/refs/heads").is_dir() {
            println!("cargo::rerun-if-changed=.git/refs/heads");
        }
    }

    let git = Gitcl::builder().branch(true).sha(false).build();
    Emitter::default().add_instructions(&git)?.emit()?;
    Ok(())
}
