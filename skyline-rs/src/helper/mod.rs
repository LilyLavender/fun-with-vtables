use super::*;

pub unsafe fn read<T: Copy>(ptr: *const u8, offset: usize) -> T {
    (ptr.add(offset) as *const T).read_unaligned()
}

pub unsafe fn write<T>(ptr: *mut u8, offset: usize, value: T) {
    (ptr.add(offset) as *mut T).write_unaligned(value)
}

pub unsafe fn owner_boma(weapon_boma: *mut BattleObjectModuleAccessor) -> *mut BattleObjectModuleAccessor {
    let owner_id = WorkModule::get_int(weapon_boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    if sv_battle_object::category(owner_id) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
        return core::ptr::null_mut();
    }
    sv_battle_object::module_accessor(owner_id)
}
