use super::*;

// Checks whether if the projectile should instantly kill or not
// Only works for Hero
unsafe extern "C" fn check_instant_death(obj: *mut u8, weapon: &mut BattleObject, target_object_id: u32) -> bool {
    let original: extern "C" fn(*mut u8, &mut BattleObject, u32) -> bool = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_BRAVE_DEATHBALL, WeaponVtableSlot::Unk91),
    );
    let rolled = original(obj, weapon, target_object_id);
    rolled || sv_battle_object::category(target_object_id) == *BATTLE_OBJECT_CATEGORY_FIGHTER
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_BRAVE_DEATHBALL, WeaponVtableSlot::Unk91, check_instant_death as usize);
}
