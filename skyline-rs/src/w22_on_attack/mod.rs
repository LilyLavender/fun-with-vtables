use super::*;

// Runs when an article hits and is not reflected
// "power" is the raw damage before any multipliers
unsafe extern "C" fn on_attack(obj: *mut u8, weapon: &mut BattleObject, event: *mut u8, log: *mut u8, power: f32) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8, *mut u8, f32) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_FOX_BLASTER_BULLET, WeaponVtableSlot::WeaponOnAttackLog),
    );
    original(obj, weapon, event, log, power);

    let owner = owner_boma(weapon.module_accessor);
    if !owner.is_null() && power > 0.0 {
        DamageModule::heal(owner, -power, 0);
    }
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_FOX_BLASTER_BULLET, WeaponVtableSlot::WeaponOnAttackLog, on_attack as usize);
}
