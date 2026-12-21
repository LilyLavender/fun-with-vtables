use super::*;

// Weapon's hurtbox was hit by an attack
unsafe extern "C" fn on_damage_hit(obj: *mut u8, weapon: &mut BattleObject, event: *mut u8) {
    let boma = weapon.module_accessor;
    let damage: f32 = read(event, 0xc);
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_PACMAN_FIREHYDRANT, WeaponVtableSlot::Unk37),
    );
    original(obj, weapon, event);

    // Reset HP to what it was before the hit and shoot water
    let hp_after = WorkModule::get_int(boma, *WEAPON_PACMAN_FIREHYDRANT_INSTANCE_WORK_ID_INT_HP);
    WorkModule::set_int(boma, hp_after + damage as i32, *WEAPON_PACMAN_FIREHYDRANT_INSTANCE_WORK_ID_INT_HP);
    WorkModule::set_int(boma, 1, *WEAPON_PACMAN_FIREHYDRANT_INSTANCE_WORK_ID_INT_WAIT_SHOOT);
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_PACMAN_FIREHYDRANT, WeaponVtableSlot::Unk37, on_damage_hit as usize);
}
