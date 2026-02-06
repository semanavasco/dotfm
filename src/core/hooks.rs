use std::{path::PathBuf, process::Command};

use crate::core::{config::HookType, error::Error};

pub fn run(
    hooks: Option<&crate::core::config::Hooks>,
    hook: &HookType,
    repo_root: &std::path::Path,
) -> Result<(), Error> {
    let Some(hooks) = hooks else {
        return Ok(());
    };

    let Some(script_path) = hooks.get(hook) else {
        return Ok(());
    };

    let expanded_path = shellexpand::full(script_path)?;
    let path = PathBuf::from(expanded_path.to_string());

    if !path.exists() {
        return Err(Error::Msg(format!(
            "Hook script does not exist: {}",
            path.display()
        )));
    }

    println!("Running {} hook: {}", hook, path.display());

    let status = Command::new(&path)
        .current_dir(repo_root)
        .status()
        .map_err(|e| Error::Msg(format!("Failed to execute {} hook: {}", hook, e)))?;

    if !status.success() {
        let exit_code = status.code().unwrap_or(-1);
        return Err(Error::Msg(format!(
            "{} hook failed with exit code {}",
            hook, exit_code
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::Hooks;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    fn create_test_script(dir: &std::path::Path, name: &str, exit_code: i32) -> PathBuf {
        let script_path = dir.join(name);
        fs::write(&script_path, format!("#!/bin/sh\nexit {}\n", exit_code)).unwrap();
        fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755)).unwrap();
        script_path
    }

    #[test]
    fn run_hook_no_hooks_configured() {
        let temp_dir = std::env::temp_dir().join("dotfm_test_no_hooks");
        fs::create_dir_all(&temp_dir).unwrap();

        let result = run(None, &HookType::PrePush, &temp_dir);
        assert!(result.is_ok());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn run_hook_not_set() {
        let temp_dir = std::env::temp_dir().join("dotfm_test_hook_not_set");
        fs::create_dir_all(&temp_dir).unwrap();

        let hooks = Hooks::default();
        let result = run(Some(&hooks), &HookType::PrePush, &temp_dir);
        assert!(result.is_ok());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn run_hook_success() {
        let temp_dir = std::env::temp_dir().join("dotfm_test_hook_success");
        fs::create_dir_all(&temp_dir).unwrap();

        let script = create_test_script(&temp_dir, "pre_push.sh", 0);
        let mut hooks = Hooks::default();
        hooks.set(&HookType::PrePush, script.to_string_lossy().to_string());

        let result = run(Some(&hooks), &HookType::PrePush, &temp_dir);
        assert!(result.is_ok());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn run_hook_failure() {
        let temp_dir = std::env::temp_dir().join("dotfm_test_hook_failure");
        fs::create_dir_all(&temp_dir).unwrap();

        let script = create_test_script(&temp_dir, "pre_push.sh", 1);
        let mut hooks = Hooks::default();
        hooks.set(&HookType::PrePush, script.to_string_lossy().to_string());

        let result = run(Some(&hooks), &HookType::PrePush, &temp_dir);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("exit code 1"));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn run_hook_script_not_found() {
        let temp_dir = std::env::temp_dir().join("dotfm_test_hook_not_found");
        fs::create_dir_all(&temp_dir).unwrap();

        let mut hooks = Hooks::default();
        hooks.set(&HookType::PrePush, "/nonexistent/script.sh".to_string());

        let result = run(Some(&hooks), &HookType::PrePush, &temp_dir);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("does not exist"));

        fs::remove_dir_all(&temp_dir).ok();
    }
}
