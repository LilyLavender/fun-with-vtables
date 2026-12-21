use super::*;

// Runs on a projectile that is reflected
// Summons sys_smash_flash on it
unsafe extern "C" fn on_reflect(obj: *mut u8, weapon: &mut BattleObject) -> bool {
    let zero = Vector3f{ x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req_on_joint(
        weapon.module_accessor,
        Hash40::new("sys_smash_flash"),
        Hash40::new("top"),
        &zero, &zero, 1.0, &zero, &zero,
        false, 0, 0, 0,
    );

    let original: extern "C" fn(*mut u8, &mut BattleObject) -> bool = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_GEKKOUGA_SHURIKEN, WeaponVtableSlot::Unk30),
    );
    original(obj, weapon)
}

// One step of the projectile reflect system, controls the speed change
// This example takes the speed and multiplies it by 3.0
unsafe extern "C" fn apply_reflect_speed_life(obj: *mut u8, weapon: &mut BattleObject, speed_mul: f32, life_mul: f32) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, f32, f32) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_GEKKOUGA_SHURIKEN, WeaponVtableSlot::OnWeaponReflect),
    );

    let new_speed = speed_mul * 3.0;
    original(obj, weapon, new_speed, life_mul);
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_GEKKOUGA_SHURIKEN, WeaponVtableSlot::Unk30, on_reflect as usize);
    replace_weapon_vtable(*WEAPON_KIND_GEKKOUGA_SHURIKEN, WeaponVtableSlot::OnWeaponReflect, apply_reflect_speed_life as usize);
}
