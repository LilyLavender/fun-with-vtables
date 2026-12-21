use super::*;

// Runs when the game is paused
// Hide Bayonetta
unsafe extern "C" fn on_pause(obj: *mut u8, fighter: &mut BattleObject) {
    VisibilityModule::set_whole(fighter.module_accessor, false);

    let original: extern "C" fn(*mut u8, &mut BattleObject) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_BAYONETTA, FighterVtableSlot::OnPause),
    );
    original(obj, fighter);
}

// Runs when the game is unpaused
// Unhide Bayonetta
unsafe extern "C" fn on_unpause(obj: *mut u8, fighter: &mut BattleObject) {
    VisibilityModule::set_whole(fighter.module_accessor, true);

    let original: extern "C" fn(*mut u8, &mut BattleObject) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_BAYONETTA, FighterVtableSlot::OnUnpause),
    );
    original(obj, fighter);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_BAYONETTA, FighterVtableSlot::OnPause, on_pause as usize);
    replace_fighter_vtable(*FIGHTER_KIND_BAYONETTA, FighterVtableSlot::OnUnpause, on_unpause as usize);
}
