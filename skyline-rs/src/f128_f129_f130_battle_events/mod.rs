use super::*;

// If another fighter is damaged, summon a flash effect
unsafe extern "C" fn on_fighter_damage(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk128),
    );
    original(obj, fighter, event);

    if is_other_fighter(fighter, event) {
        let zero = Vector3f{ x: 0.0, y: 0.0, z: 0.0 };
        EffectModule::req_on_joint(
            fighter.module_accessor,
            Hash40::new("sys_smash_flash"),
            Hash40::new("head"),
            &zero, &zero, 1.0, &zero, &zero,
            false, 0, 0, 0,
        );
    }
}

unsafe extern "C" fn on_fighter_damage_change(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk129),
    );
    original(obj, fighter, event);
}

// If another fighter is killed, heal 10%
unsafe extern "C" fn on_fighter_dead(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk130),
    );
    original(obj, fighter, event);

    if is_other_fighter(fighter, event) {
        DamageModule::heal(fighter.module_accessor, -10.0, 0);
    }
}

unsafe fn is_other_fighter(fighter: &mut BattleObject, event: *mut u8) -> bool {
    let own_entry = WorkModule::get_int(fighter.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID);
    read::<i32>(event, 0xc) != own_entry
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk128, on_fighter_damage as usize);
    replace_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk129, on_fighter_damage_change as usize);
    replace_fighter_vtable(*FIGHTER_KIND_LUIGI, FighterVtableSlot::Unk130, on_fighter_dead as usize);
}
