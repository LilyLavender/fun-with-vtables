use super::*;

// If reflector reflects something, heal 10%
unsafe extern "C" fn on_reflector_collision(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_PIT, FighterVtableSlot::Unk53),
    );
    original(obj, fighter, event);

    DamageModule::heal(fighter.module_accessor, -10.0, 0);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_PIT, FighterVtableSlot::Unk53, on_reflector_collision as usize);
}
