use super::*;

// Don't disappear on hit
unsafe extern "C" fn on_generate_setup(obj: *mut u8, weapon: &mut BattleObject, gen_params: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_SAMUS_CSHOT, WeaponVtableSlot::WeaponGenerate1),
    );
    original(obj, weapon, gen_params);

    // 0x90 allows not disappearing on hit
    write::<u8>(weapon as *mut BattleObject as *mut u8, 0x90, 1);

    // Clear bonus atk when hitting a weapon
    AttackModule::set_power_mul(weapon.module_accessor, 1.0);
}

// Increase dmg by 1.25x when piercing a fighter
unsafe extern "C" fn on_attack_hit(obj: *mut u8, weapon: &mut BattleObject, mask: u32) -> bool {
    if mask & 0x13 != 0 {
        let boma = weapon.module_accessor;
        let power_mul = AttackModule::power_mul(boma) * 1.25;
        AttackModule::set_power_mul(boma, power_mul);
    }

    let original: extern "C" fn(*mut u8, &mut BattleObject, u32) -> bool = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_SAMUS_CSHOT, WeaponVtableSlot::WeaponOnAttackMask),
    );
    original(obj, weapon, mask)
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_SAMUS_CSHOT, WeaponVtableSlot::WeaponGenerate1, on_generate_setup as usize);
    replace_weapon_vtable(*WEAPON_KIND_SAMUS_CSHOT, WeaponVtableSlot::WeaponOnAttackMask, on_attack_hit as usize);
}
