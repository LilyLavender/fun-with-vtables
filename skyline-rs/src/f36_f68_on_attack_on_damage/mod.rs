use super::*;

// Grow relative to damage dealt
unsafe extern "C" fn on_attack(obj: *mut u8, fighter: &mut BattleObject, log: *mut u8, value: f32) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8, f32) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_PURIN, FighterVtableSlot::OnAttack),
    );
    original(obj, fighter, log, value);

    if value > 0.0 {
        add_scale(fighter, value * 0.02);
    }
}

// Shrink relative to damage taken
unsafe extern "C" fn on_damage(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_PURIN, FighterVtableSlot::OnDamage),
    );
    original(obj, fighter, event);

    let record: *const u8 = read(event, 0x10);
    if record.is_null() {
        return;
    }
    let damage: f32 = read(record, 0x4);
    if damage > 0.0 {
        add_scale(fighter, -damage * 0.02);
    }
}

// Helper to adjust scale of fighter
unsafe fn add_scale(fighter: &mut BattleObject, amount: f32) {
    let boma = fighter.module_accessor;
    let scale = (PostureModule::scale(boma) + amount).max(0.2);
    PostureModule::set_scale(boma, scale, false);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_PURIN, FighterVtableSlot::OnAttack, on_attack as usize);
    replace_fighter_vtable(*FIGHTER_KIND_PURIN, FighterVtableSlot::OnDamage, on_damage as usize);
}
