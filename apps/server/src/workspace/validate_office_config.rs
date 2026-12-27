use super::is_program_name::is_program_name;
use super::office_config::OfficeConfig;
use super::require_workspace_path::require_workspace_path as check_path;
use super::validate_company_config::validate_company_config;
use super::validate_home_config::validate_home_config;
use super::validate_work_config::validate_work_config;
use crate::validation::require_filled::require_filled as check_filled;

/// Checks what serde can't, and names the first wrong field the way `office.yml` writes it, such as
/// `writers.hr-policy.paths`.
pub fn validate_office_config(config: &OfficeConfig) -> Result<(), String> {
    if let Some(main) = config.multirepo.as_ref().and_then(|multirepo| multirepo.main.as_ref()) {
        check_path("multirepo.main", main)?;
    }
    validate_home_config(config)?;
    check_path("agents", &config.agents)?;
    check_filled("coordinator.agent", &config.coordinator.agent)?;
    for (field, value) in [
        ("coordinator.department", &config.coordinator.department),
        ("coordinator.model", &config.coordinator.model),
        ("coordinator.backup-model", &config.coordinator.backup_model),
    ] {
        if let Some(value) = value {
            check_filled(field, value)?;
        }
    }
    if config.coordinator.backup_model.is_some() && config.coordinator.backup_model == config.coordinator.model {
        return Err("coordinator.backup-model: must be another model than coordinator.model".to_owned());
    }
    for (field, value) in [
        ("coordinator.person", &config.coordinator.person),
        ("coordinator.instructions", &config.coordinator.instructions),
        ("assistant.person", &config.assistant.person),
    ] {
        if let Some(value) = value {
            check_path(field, value)?;
        }
    }
    validate_company_config(&config.company)?;
    if let Some(org) = &config.sign_in.github_org {
        check_filled("sign-in.github-org", org)?;
    }
    for (room, departments) in &config.rooms {
        check_filled("rooms", room)?;
        for (index, department) in departments.iter().enumerate() {
            check_filled(&format!("rooms.{room}.{index}"), department)?;
        }
    }
    for (name, writer) in &config.writers {
        check_filled("writers", name)?;
        if writer.paths.is_empty() {
            return Err(format!("writers.{name}.paths: must name at least one path"));
        }
        for (index, path) in writer.paths.iter().enumerate() {
            check_path(&format!("writers.{name}.paths.{index}"), path)?;
        }
        for (index, program) in writer.programs.iter().enumerate() {
            if !is_program_name(program) {
                return Err(format!("writers.{name}.programs.{index}: must be a program's name"));
            }
        }
        for (index, command) in writer.commands.iter().enumerate() {
            check_filled(&format!("writers.{name}.commands.{index}"), command)?;
        }
    }

    validate_work_config(&config.work)
}
