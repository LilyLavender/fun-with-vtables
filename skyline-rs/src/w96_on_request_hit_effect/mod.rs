use super::*;

// SEE ALSO f144. This is the weapon variant of on_request_hit_effect.
// A more detailed example exists for the fighter variant, this is more slimmed down
unsafe extern "C" fn request_hit_effect(
    obj: *mut u8,
    weapon: &mut BattleObject,
    effect_boma: *mut BattleObjectModuleAccessor,
    attack_data: *mut u8,
    x4: *mut u8,
    size_record: *mut u8,
    pos: *const Vector3f,
    rot: *const Vector3f,
    v0: f32,
    v1: f32,
    size: f32,
    handle_arg: i32,
    curtail: bool,
) -> u64 {
    let original: unsafe extern "C" fn(
        *mut u8, &mut BattleObject, *mut BattleObjectModuleAccessor, *mut u8, *mut u8, *mut u8,
        *const Vector3f, *const Vector3f, f32, f32, f32, i32, bool,
    ) -> u64 = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_SZEROSUIT_PARALYZER_BULLET, WeaponVtableSlot::Unk96),
    );
    let attr = original(obj, weapon, effect_boma, attack_data, x4, size_record, pos, rot, v0, v1, size, handle_arg, curtail);

    // If using the paralyze attribute, summon effects for the fire one instead
    // Doesn't override the functionality, ONLY the effects. This example will have the functionality of paralyze & the effects of fire
    if attr & 0xff_ffff_ffff == hash40("collision_attr_paralyze") {
        return hash40("collision_attr_fire");
    }
    attr
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_SZEROSUIT_PARALYZER_BULLET, WeaponVtableSlot::Unk96, request_hit_effect as usize);
}
