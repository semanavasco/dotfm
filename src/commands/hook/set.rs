use std::path::PathBuf;

use crate::{
    GlobalConfig,
    core::{config::HookType, error::Error, repo::Repo},
};

pub fn set(repository: Option<PathBuf>, hook: HookType, path: String) -> Result<(), Error> {
    let repo_path = GlobalConfig::get_repository_path(repository)?;
    let mut repo = Repo::load_at(repo_path)?;

    let expanded_path = shellexpand::full(&path)?;
    let script_path = PathBuf::from(expanded_path.to_string());

    if !script_path.exists() {
        return Err(Error::Msg(format!(
            "Script does not exist: {}",
            script_path.display()
        )));
    }

    let hooks = repo.config.hooks.get_or_insert_with(Default::default);
    hooks.set(&hook, path.clone());

    repo.config.save(repo.config_path())?;
    println!("Set {} hook to: {}", hook, path);
    Ok(())
}
