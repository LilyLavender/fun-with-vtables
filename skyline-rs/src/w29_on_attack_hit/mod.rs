use super::*;

// Do not disappear when hitting shield
// This is pretty much exactly what articles that don't disappear on shield do in vanilla, such as koopa_breath
unsafe extern "C" fn on_attack_hit(obj: *mut u8, weapon: &mut BattleObject, mask: u32) -> bool {
    if mask & 0x6 != 0 {
        return false;
    }

    let original: extern "C" fn(*mut u8, &mut BattleObject, u32) -> bool = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_PITB_BOWARROW, WeaponVtableSlot::WeaponOnAttackMask),
    );
    original(obj, weapon, mask)
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_PITB_BOWARROW, WeaponVtableSlot::WeaponOnAttackMask, on_attack_hit as usize);
}
