use super::*;
use smash::app::{lua_bind::Article, ArticleOperationTarget};

// Runs when a weapon is removed
unsafe extern "C" fn on_remove(obj: *mut u8, weapon: &mut BattleObject) {
    let boma = weapon.module_accessor;
    let position = *PostureModule::pos(boma);
    let owner = owner_boma(boma);

    let original: extern "C" fn(*mut u8, &mut BattleObject) = core::mem::transmute(
        get_original_weapon_vtable(*WEAPON_KIND_GAMEWATCH_FOOD, WeaponVtableSlot::OnWeaponRemove),
    );
    original(obj, weapon);

    if owner.is_null() {
        return;
    }

    // Summon a bomb article
    let bomb_kind = *FIGHTER_GAMEWATCH_GENERATE_ARTICLE_BOMB;
    ArticleModule::generate_article(owner, bomb_kind, false, -1);
    let article = ArticleModule::get_article(owner, bomb_kind);
    if article.is_null() {
        return;
    }
    
    // Let go of the bomb & move to where food was
    ArticleModule::shoot(owner, bomb_kind, ArticleOperationTarget(*ARTICLE_OPE_TARGET_LAST), false);
    let bomb = sv_battle_object::module_accessor(Article::get_battle_object_id(article) as u32);
    if !bomb.is_null() {
        PostureModule::set_pos(bomb, &Vector3f{ x: position.x, y: position.y, z: position.z });
    }
}

pub fn install() {
    replace_weapon_vtable(*WEAPON_KIND_GAMEWATCH_FOOD, WeaponVtableSlot::OnWeaponRemove, on_remove as usize);
}
