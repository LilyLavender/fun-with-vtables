use super::*;

// When Kirby uses collision_attr_normal, play custom effects instead.
// The custom effects in question are just Sora's hit effects renamed and put into Kirby's .eff
unsafe extern "C" fn request_hit_effect(
    obj: *mut u8,
    fighter: &mut BattleObject,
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
    // Get original collision_attr
    let attr: u64 = read(attack_data, 0x58);
    // If original is NOT normal (the one we're replacing), ret original
    if attr & 0xff_ffff_ffff != hash40("collision_attr_normal") || size_record.is_null() {
        let original: unsafe extern "C" fn(
            *mut u8, &mut BattleObject, *mut BattleObjectModuleAccessor, *mut u8, *mut u8, *mut u8,
            *const Vector3f, *const Vector3f, f32, f32, f32, i32, bool,
        ) -> u64 = core::mem::transmute(
            get_original_fighter_vtable(*FIGHTER_KIND_KIRBY, FighterVtableSlot::Unk144),
        );
        return original(obj, fighter, effect_boma, attack_data, x4, size_record, pos, rot, v0, v1, size, handle_arg, curtail);
    }

    // Then, if we ARE using normal, play the Sora effects
    
    // This determines which effects we're spawning.
    // Typically you can get away with just using one (see w96),
    // but here I'd like to recreate Sora's as faithfully as possible, which have a small and medium variant
    let large_from: f32 = read(size_record, 0x10);
    let (slash, shock) = if size < large_from {
        ("kirby_hit_cut_s", "kirby_hit_cut_shock_s")
    } else {
        ("kirby_hit_cut_m", "kirby_hit_cut_shock_m")
    };

    // Curtailing is optional and doesn't do much, but it's kept because Sora does it in vanilla
    // This function curtails the next effect to spawn (which in this case is just the slash one)
    // It will not spawn any emitters with the 0x8 flag, which I assume just refers to the ones that are able to get curtailed
    if curtail {
        EffectModule::preset_curtail_emitter(effect_boma);
    }

    // Actually summon the effects
    EffectModule::req(effect_boma, Hash40::new(slash), pos, rot, size, 0, -1, false, handle_arg);
    EffectModule::req(effect_boma, Hash40::new(shock), pos, rot, size, 0, -1, false, handle_arg);

    // The collision_attr whose effects should be played.
    // Use invalid if you've already played effects above or want to clear out a vanilla one
    hash40("collision_attr_invalid")
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_KIRBY, FighterVtableSlot::Unk144, request_hit_effect as usize);
}
