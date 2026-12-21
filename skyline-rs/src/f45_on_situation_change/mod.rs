use super::*;

// Runs when situation is changed
unsafe extern "C" fn on_situation_change(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let boma = fighter.module_accessor;
    let old_situation = StatusModule::situation_kind(boma);
    let new_situation: i32 = read(event, 0xc);

    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_LITTLEMAC, FighterVtableSlot::OnSituationChange2),
    );
    original(obj, fighter, event);

    // When landing, spawn the score aura eff
    if old_situation == *SITUATION_KIND_AIR
    && new_situation == *SITUATION_KIND_GROUND {
        let zero = Vector3f{ x: 0.0, y: 0.0, z: 0.0 };
        EffectModule::req_on_joint(
            boma,
            Hash40::new("sys_score_aura"),
            Hash40::new("top"),
            &zero, &zero, 1.0, &zero, &zero,
            false, 0, 0, 0,
        );
    }
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_LITTLEMAC, FighterVtableSlot::OnSituationChange2, on_situation_change as usize);
}
