use super::*;

// Pretty self-explanatory ain't it
unsafe extern "C" fn is_pocketable(_obj: *mut u8, _weapon: &mut BattleObject) -> bool {
    false
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_EFLAME_ESWORD, WeaponVtableSlot::Unk58, is_pocketable as usize);
}
