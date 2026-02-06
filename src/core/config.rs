use std::collections::HashMap;
use std::path::Path;

use crate::core::error::Error;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub name: String,
    pub author: String,
    pub files: Option<HashMap<String, String>>,
    pub packages: Option<HashMap<String, PackageManager>>,
    pub hooks: Option<Hooks>,
}

impl Config {
    pub fn new(name: String, author: String) -> Self {
        Config {
            name,
            author,
            files: None,
            packages: None,
            hooks: None,
        }
    }

    pub fn load(file_path: &Path) -> Result<Self, Error> {
        if !file_path.exists() {
            return Err(Error::Msg("Configuration file not found".to_string()));
        }
        let content = std::fs::read_to_string(file_path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self, file_path: &Path) -> Result<(), Error> {
        let content = toml::to_string(self)?;
        std::fs::write(file_path, content)?;
        Ok(())
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PackageManager {
    pub install_cmd: String,
    pub dependencies: Vec<String>,
    pub optional: Vec<String>,
}

impl PackageManager {
    pub fn new(install_cmd: String) -> Self {
        PackageManager {
            install_cmd,
            dependencies: Vec::new(),
            optional: Vec::new(),
        }
    }

    pub fn install_cmd(&self, optional: bool) -> String {
        if !optional {
            format!("{} {}", self.install_cmd, self.dependencies.join(" "))
        } else {
            format!(
                "{} {} {}",
                self.install_cmd,
                self.dependencies.join(" "),
                self.optional.join(" ")
            )
        }
    }
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Hooks {
    pub pre_push: Option<String>,
    pub post_push: Option<String>,
    pub pre_pull: Option<String>,
    pub post_pull: Option<String>,
    pub pre_install: Option<String>,
    pub post_install: Option<String>,
}

impl Hooks {
    pub fn get(&self, hook: &HookType) -> Option<&String> {
        match hook {
            HookType::PrePush => self.pre_push.as_ref(),
            HookType::PostPush => self.post_push.as_ref(),
            HookType::PrePull => self.pre_pull.as_ref(),
            HookType::PostPull => self.post_pull.as_ref(),
            HookType::PreInstall => self.pre_install.as_ref(),
            HookType::PostInstall => self.post_install.as_ref(),
        }
    }

    pub fn set(&mut self, hook: &HookType, path: String) {
        match hook {
            HookType::PrePush => self.pre_push = Some(path),
            HookType::PostPush => self.post_push = Some(path),
            HookType::PrePull => self.pre_pull = Some(path),
            HookType::PostPull => self.post_pull = Some(path),
            HookType::PreInstall => self.pre_install = Some(path),
            HookType::PostInstall => self.post_install = Some(path),
        }
    }

    pub fn remove(&mut self, hook: &HookType) -> Result<(), Error> {
        let field = match hook {
            HookType::PrePush => &mut self.pre_push,
            HookType::PostPush => &mut self.post_push,
            HookType::PrePull => &mut self.pre_pull,
            HookType::PostPull => &mut self.post_pull,
            HookType::PreInstall => &mut self.pre_install,
            HookType::PostInstall => &mut self.post_install,
        };

        if field.is_none() {
            Err(Error::Msg(format!("{} hook isn't set up", hook)))
        } else {
            *field = None;
            Ok(())
        }
    }

    pub fn is_empty(&self) -> bool {
        self.pre_push.is_none()
            && self.post_push.is_none()
            && self.pre_pull.is_none()
            && self.post_pull.is_none()
            && self.pre_install.is_none()
            && self.post_install.is_none()
    }
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum HookType {
    PrePush,
    PostPush,
    PrePull,
    PostPull,
    PreInstall,
    PostInstall,
}

impl std::fmt::Display for HookType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HookType::PrePush => write!(f, "pre_push"),
            HookType::PostPush => write!(f, "post_push"),
            HookType::PrePull => write!(f, "pre_pull"),
            HookType::PostPull => write!(f, "post_pull"),
            HookType::PreInstall => write!(f, "pre_install"),
            HookType::PostInstall => write!(f, "post_install"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_hooks() {
        let mut hooks = Hooks::default();
        hooks.set(&HookType::PrePull, "$HOME/dotfiles/pre_pull.sh".to_string());

        let config = Config {
            name: "dotfiles".to_string(),
            author: "svasco".to_string(),
            files: None,
            packages: None,
            hooks: Some(hooks),
        };

        let config_str = toml::to_string(&config).expect("Couldn't parse config");

        assert_eq!(
            config_str,
            "name = \"dotfiles\"\nauthor = \"svasco\"\n\n[hooks]\npre_pull = \"$HOME/dotfiles/pre_pull.sh\"\n"
        )
    }
}
