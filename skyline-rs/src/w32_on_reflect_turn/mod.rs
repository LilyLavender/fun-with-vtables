use super::*;

// One step of the projectile reflect system, controls the turning & team change
// This example only handles team change, so the projectile's momentum gets cleared
unsafe extern "C" fn on_reflect_turn(_obj: *mut u8, weapon: &mut BattleObject) {
    let boma = weapon.module_accessor;
    let team = ReflectModule::team_no(boma) as i32;
    let reflector_id = ReflectModule::object_id(boma) as u32;

    TeamModule::set_team(boma, team, true);
    TeamModule::set_hit_team(boma, team);
    TeamModule::set_team_owner_id(boma, reflector_id);
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_KROOL_IRONBALL, WeaponVtableSlot::Unk32, on_reflect_turn as usize);
}
