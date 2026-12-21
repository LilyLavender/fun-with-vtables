use super::*;

// When add_damage is used directly on a fighter to add self damage or heal
unsafe extern "C" fn on_add_damage(obj: *mut u8, fighter: &mut BattleObject, amount: f32) {
    let original: extern "C" fn(*mut u8, &mut BattleObject, f32) = core::mem::transmute(
        get_original_fighter_vtable(*FIGHTER_KIND_KIRBY, FighterVtableSlot::Unk72),
    );
    original(obj, fighter, amount);

    // When healing, grow by 1.1x
    let boma = fighter.module_accessor;
    let before = f32::from_bits(last_damage(boma).load(Ordering::Relaxed));
    let now = DamageModule::damage(boma, 0);
    last_damage(boma).store(now.to_bits(), Ordering::Relaxed);
    if amount < 0.0 && (before > 0.0 || now > 0.0) {
        PostureModule::set_scale(boma, PostureModule::scale(boma) * 1.1, false);
    }
}

// Below are helpers to handle making sure Kirby actually heals
static LAST_DAMAGE: [AtomicU32; 8] = [const { AtomicU32::new(0) }; 8];

unsafe fn last_damage(boma: *mut BattleObjectModuleAccessor) -> &'static AtomicU32 {
    let entry_id = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
    &LAST_DAMAGE[entry_id % LAST_DAMAGE.len()]
}

unsafe extern "C" fn remember_damage(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    last_damage(boma).store(DamageModule::damage(boma, 0).to_bits(), Ordering::Relaxed);
}

pub fn install() {
    replace_fighter_vtable(*FIGHTER_KIND_KIRBY, FighterVtableSlot::Unk72, on_add_damage as usize);
    Agent::new("kirby").on_line(Main, remember_damage).install();
}
