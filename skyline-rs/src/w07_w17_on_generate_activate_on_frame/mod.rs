use super::*;

// Become larger by a factor of 1.03x per frame
unsafe extern "C" fn on_frame(obj: *mut u8, weapon: &mut BattleObject) {
    let original: extern "C" fn(*mut u8, &mut BattleObject) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_RIDLEY_BREATH, WeaponVtableSlot::Unk17),
    );
    original(obj, weapon);

    let boma = weapon.module_accessor;
    let scale = PostureModule::scale(boma) * 1.03;
    PostureModule::set_scale(boma, scale, false);
    AttackModule::set_attack_scale(boma, scale, true);
}

// Helper, sets scale of new projectiles to default
unsafe extern "C" fn on_generate_activate(obj: *mut u8, weapon: &mut BattleObject, gen_params: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_RIDLEY_BREATH, WeaponVtableSlot::WeaponGenerate2),
    );
    original(obj, weapon, gen_params);

    let boma = weapon.module_accessor;
    PostureModule::set_scale(boma, 1.0, false);
    AttackModule::set_attack_scale(boma, 1.0, true);
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_RIDLEY_BREATH, WeaponVtableSlot::WeaponGenerate2, on_generate_activate as usize);
    replace_weapon_vtable(*WEAPON_KIND_RIDLEY_BREATH, WeaponVtableSlot::Unk17, on_frame as usize);
}
