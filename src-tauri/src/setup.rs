//! Checklist of files the person supplies through their emulator's own Linux settings.

use crate::{installer, registry};
use serde::Serialize;
use tauri::AppHandle;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemStatus {
    label: String,
    required: bool,
    note: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSetup {
    system_id: String,
    system_name: String,
    emulator: String,
    installed: bool,
    intro: Option<String>,
    items: Vec<ItemStatus>,
}

#[tauri::command]
pub fn check_setup(app: AppHandle) -> Result<Vec<SystemSetup>, String> {
    let reg = registry::load(&app)?;
    Ok(reg.systems.into_iter().filter_map(|s| {
        let def = s.setup?;
        let installed = installer::emu_dir(&app, &installer::slug(&s.emulator))
            .ok()
            .and_then(|d| installer::read_installed(&d))
            .is_some();
        Some(SystemSetup {
            system_id: s.id,
            system_name: s.name,
            emulator: s.emulator,
            installed,
            intro: def.intro,
            items: def.items.into_iter().map(|it| ItemStatus {
                label: it.label,
                required: it.required,
                note: it.note,
            }).collect(),
        })
    }).collect())
}
