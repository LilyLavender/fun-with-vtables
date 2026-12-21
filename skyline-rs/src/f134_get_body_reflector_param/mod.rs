use super::*;
use smash::app::{ItemKind, ShieldStatus};

// Helper that rets true if the fighter is crouching
unsafe fn is_crouching_status(status: i32) -> bool {
    let crouching_status = [
        *FIGHTER_STATUS_KIND_SQUAT,
        *FIGHTER_STATUS_KIND_SQUAT_WAIT,
        *FIGHTER_STATUS_KIND_SQUAT_F,
        *FIGHTER_STATUS_KIND_SQUAT_B,
    ];
    crouching_status.contains(&status)
}

// Return true (this body is reflecting) if crouching
unsafe extern "C" fn get_body_reflector_param(
    obj: *mut u8,
    fighter: &mut BattleObject,
    attack_mul: *mut f32,
    speed_mul: *mut f32,
    life_mul: *mut f32,
) -> bool {
    if is_crouching_status(StatusModule::status_kind(fighter.module_accessor)) {
        *attack_mul = 1.0;
        *speed_mul = 1.0;
        *life_mul = 1.0;
        return true;
    }

    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut f32, *mut f32, *mut f32) -> bool = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_ROBOT, FighterVtableSlot::Unk134),
    );
    original(obj, fighter, attack_mul, speed_mul, life_mul)
}

// Ran whenever status changes
// get_body_reflector_param isn't ran always, so this makes sure that reflectors get toggled when crouching or uncrouching
unsafe extern "C" fn on_status_change(obj: *mut u8, fighter: &mut BattleObject) {
    let original: extern "C" fn(*mut u8, &mut BattleObject) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_ROBOT, FighterVtableSlot::OnStatusChange2),
    );
    original(obj, fighter);

    let boma = fighter.module_accessor;
    let now = is_crouching_status(StatusModule::status_kind(boma));
    let before = is_crouching_status(StatusModule::prev_status_kind(boma, 0));

    if now && !before {
        ReflectorModule::set_attack_mul(boma, 1.0, *FIGHTER_REFLECTOR_GROUP_HIT);
        ReflectorModule::set_speed_mul(boma, 1.0, *FIGHTER_REFLECTOR_GROUP_HIT);
        ReflectorModule::set_life_mul(boma, 1.0, *FIGHTER_REFLECTOR_GROUP_HIT);
        ReflectorModule::set_status_all(boma, ShieldStatus(*SHIELD_STATUS_NORMAL_GLOBAL), *FIGHTER_REFLECTOR_GROUP_HIT);
        WorkModule::on_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_HIT_REFLECTOR);
    } else if before && !now {
        // Handles an edge case with the franklin badge
        if !ItemModule::is_attach_item(boma, ItemKind(*ITEM_KIND_BADGE)) {
            ReflectorModule::set_status_all(boma, ShieldStatus(*SHIELD_STATUS_NONE), *FIGHTER_REFLECTOR_GROUP_HIT);
            WorkModule::off_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_HIT_REFLECTOR);
        }
    }
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_ROBOT, FighterVtableSlot::Unk134, get_body_reflector_param as usize);
    replace_fighter_vtable(*FIGHTER_KIND_ROBOT, FighterVtableSlot::OnStatusChange2, on_status_change as usize);
}
