use super::*;

// If something hits shield, transition to neutral special attack immediately
unsafe extern "C" fn on_shield_collision(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_DONKEY, FighterVtableSlot::OnShieldCollision),
    );
    original(obj, fighter, event);

    let boma = fighter.module_accessor;
    StatusModule::change_status_request(boma, *FIGHTER_DONKEY_STATUS_KIND_SPECIAL_N_ATTACK, false);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_DONKEY, FighterVtableSlot::OnShieldCollision, on_shield_collision as usize);
}
