use super::*;

// If in the wait status and got hit, transition into Buster Wolf immediately
unsafe extern "C" fn check_damage_reaction(obj: *mut u8, fighter: &mut BattleObject, hit_info: *mut u8) -> bool {
    let boma = fighter.module_accessor;
    if StatusModule::status_kind(boma) == *FIGHTER_STATUS_KIND_WAIT {
        StatusModule::change_status_request(boma, *FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL2, false);
        return false;
    }

    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) -> bool = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_DOLLY, FighterVtableSlot::Unk137),
    );
    original(obj, fighter, hit_info)
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_DOLLY, FighterVtableSlot::Unk137, check_damage_reaction as usize);
}
