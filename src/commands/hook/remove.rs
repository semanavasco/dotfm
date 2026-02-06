use std::path::PathBuf;

use crate::{
    GlobalConfig,
    core::{config::HookType, error::Error, repo::Repo},
};

pub fn remove(repository: Option<PathBuf>, hook: HookType) -> Result<(), Error> {
    let repo_path = GlobalConfig::get_repository_path(repository)?;
    let mut repo = Repo::load_at(repo_path)?;

    let Some(ref mut hooks) = repo.config.hooks else {
        return Err(Error::Msg("You haven't set up any hooks".to_string()));
    };

    hooks.remove(&hook)?;

    if hooks.is_empty() {
        repo.config.hooks = None;
    }

    repo.config.save(repo.config_path())?;
    println!("Removed {} hook from repository.", hook);
    Ok(())
}
