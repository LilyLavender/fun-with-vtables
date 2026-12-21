use super::*;
use {core::sync::atomic::AtomicI32, smash::app::sv_math, smash_script::macros::{COL_NORMAL, FLASH}};

// Lookup for all statuses we're disabling
unsafe fn move_statuses(index: usize) -> [i32; 3] {
    match index {
        0 => [*FIGHTER_STATUS_KIND_ATTACK, -1, -1],
        1 => [*FIGHTER_STATUS_KIND_ATTACK_DASH, -1, -1],
        2 => [*FIGHTER_STATUS_KIND_ATTACK_S3, -1, -1],
        3 => [*FIGHTER_STATUS_KIND_ATTACK_HI3, -1, -1],
        4 => [*FIGHTER_STATUS_KIND_ATTACK_LW3, -1, -1],
        5 => [*FIGHTER_STATUS_KIND_ATTACK_S4_START, *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_S4],
        6 => [*FIGHTER_STATUS_KIND_ATTACK_HI4_START, *FIGHTER_STATUS_KIND_ATTACK_HI4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_HI4],
        7 => [*FIGHTER_STATUS_KIND_ATTACK_LW4_START, *FIGHTER_STATUS_KIND_ATTACK_LW4_HOLD, *FIGHTER_STATUS_KIND_ATTACK_LW4],
        8 => [*FIGHTER_STATUS_KIND_ATTACK_AIR, -1, -1],
        9 => [*FIGHTER_STATUS_KIND_SPECIAL_N, -1, -1],
        10 => [*FIGHTER_STATUS_KIND_SPECIAL_S, -1, -1],
        11 => [*FIGHTER_STATUS_KIND_SPECIAL_LW, -1, -1],
        _ => [*FIGHTER_STATUS_KIND_CATCH, *FIGHTER_STATUS_KIND_CATCH_DASH, *FIGHTER_STATUS_KIND_CATCH_TURN],
    }
}

static DISABLED: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];
static FLASH_TIMER: [AtomicI32; 8] = [const { AtomicI32::new(0) }; 8];

unsafe fn entry_id(boma: *mut BattleObjectModuleAccessor) -> usize {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize % 8
}

// When hit, disable transitioning into one move at random
unsafe extern "C" fn on_damage(obj: *mut u8, fighter: &mut BattleObject, event: *mut u8) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, *mut u8) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::OnDamage),
    );
    original(obj, fighter, event);

    let record: *const u8 = read(event, 0x10);
    if record.is_null() || read::<f32>(record, 0x4) <= 0.0 {
        return;
    }

    let disabled = &DISABLED[entry_id(fighter.module_accessor)];
    let mask = disabled.load(Ordering::Relaxed);
    let remaining = 13 as i32 - mask.count_ones() as i32;
    if remaining <= 0 {
        return;
    }

    let mut pick = sv_math::rand(hash40("fighter"), remaining);
    for index in 0..13 {
        if mask & (1 << index) != 0 {
            continue;
        }
        if pick == 0 {
            disabled.store(mask | (1 << index), Ordering::Relaxed);
            break;
        }
        pick -= 1;
    }
}

// Do not allow transitioning into any of the disabled moves
unsafe extern "C" fn check_can_transition_status(obj: *mut u8, fighter: &mut BattleObject, status_kind: i32) -> bool {
    let entry_id = entry_id(fighter.module_accessor);
    let mask = DISABLED[entry_id].load(Ordering::Relaxed);

    for index in 0..13 {
        if mask & (1 << index) != 0 && move_statuses(index).contains(&status_kind) {
            FLASH_TIMER[entry_id].store(8, Ordering::Relaxed);
            return false;
        }
    }

    let original: extern "C" fn(*mut u8, &mut BattleObject, i32) -> bool = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::CheckCanTransitionStatus),
    );
    original(obj, fighter, status_kind)
}

// On death, put all moves back to enabled 
unsafe extern "C" fn on_reset_state(obj: *mut u8, fighter: &mut BattleObject, reason: u64, arg3: u64) -> u64 {
    DISABLED[entry_id(fighter.module_accessor)].store(0, Ordering::Relaxed);

    let original: extern "C" fn(*mut u8, &mut BattleObject, u64, u64) -> u64 = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::OnDeath),
    );
    original(obj, fighter, reason, arg3)
}

// Smashline's start callback, as a second net for resets that skip slot 7.
unsafe extern "C" fn on_start(fighter: &mut L2CFighterCommon) {
    DISABLED[entry_id(fighter.module_accessor)].store(0, Ordering::Relaxed);
}

// OPFF helper to handle flash timer & enabling on death
unsafe extern "C" fn on_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let entry_id = entry_id(boma);

    let status = StatusModule::status_kind(boma);
    if status == *FIGHTER_STATUS_KIND_DEAD
    || status == *FIGHTER_STATUS_KIND_REBIRTH {
        DISABLED[entry_id].store(0, Ordering::Relaxed);
    }

    let flash = FLASH_TIMER[entry_id].load(Ordering::Relaxed);
    if flash == 8 {
        FLASH(fighter, 1.0, 0.0, 0.0, 0.6);
    } else if flash == 1 {
        COL_NORMAL(fighter);
    }
    if flash > 0 {
        FLASH_TIMER[entry_id].store(flash - 1, Ordering::Relaxed);
    }
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::OnDamage, on_damage as usize);
    replace_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::CheckCanTransitionStatus, check_can_transition_status as usize);
    replace_fighter_vtable(*FIGHTER_KIND_MASTER, FighterVtableSlot::OnDeath, on_reset_state as usize);
    
    Agent::new("master")
        .on_start(on_start)
        .on_line(Main, on_frame)
        .install();
}
