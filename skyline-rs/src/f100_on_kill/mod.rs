use super::*;

// Runs when the specified fighter earns a kill
unsafe extern "C" fn on_kill(obj: *mut u8, fighter: &mut BattleObject, value: u32) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, u32) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_EDGE, FighterVtableSlot::Unk100),
    );
    original(obj, fighter, value);

    DamageModule::heal(fighter.module_accessor, -20.0, 0);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_EDGE, FighterVtableSlot::Unk100, on_kill as usize);
}
