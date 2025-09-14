use scrypto::prelude::*;
use crate::dex_organizer::custom_types::*;

use super::dex_organizer::dex_organizer::DEXOrganizer;

pub fn set_setting(organizer: &mut DEXOrganizer, setting: Setting) {
    let mut item_found = false;
    for i in 0..organizer.settings.items.len() {
        if organizer.settings.items[i].key == setting.key {
            organizer.settings.items[i].value = setting.value.clone();
            item_found = true;
        }
    }
    if !item_found {
        organizer.settings.items.push(setting);
    }
}
pub fn remove_setting(organizer: &mut DEXOrganizer, key: String) -> bool {
    for i in 0..organizer.settings.items.len() {
        if organizer.settings.items[i].key == key {
            let _removed_setting = organizer.settings.items.swap_remove(i);
            return true;
        }
    }
    return false;
}
