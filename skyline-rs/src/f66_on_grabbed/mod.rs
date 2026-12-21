use super::*;

// Disallow being grabbed
unsafe extern "C" fn on_grabbed(_obj: *mut u8, _fighter: &mut BattleObject, _event: *mut u8) -> bool {
    false
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_KOOPA, FighterVtableSlot::OnGrabbed, on_grabbed as usize);
}
