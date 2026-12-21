#![feature(
    concat_idents,
    proc_macro_hygiene
)]
#![allow(
    unused_imports,
    dead_code,
    non_upper_case_globals,
    non_snake_case,
    clippy::borrow_interior_mutable_const
)]

use {
    smash::{
        lua2cpp::*,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        hash40
    },
    smash_script::*,
    smashline::{*, Priority::*}
};
use helper::{owner_boma, read, write};
use core::sync::atomic::{AtomicU32, Ordering};
use smashline::{
    get_original_fighter_vtable, get_original_weapon_vtable, replace_fighter_vtable, replace_weapon_vtable,
    Agent, FighterVtableSlot, Main, WeaponVtableSlot,
};

mod helper;

#[cfg(feature = "f21_f23_on_pause_on_unpause")]
mod f21_f23_on_pause_on_unpause;
#[cfg(feature = "f36_f68_on_attack_on_damage")]
mod f36_f68_on_attack_on_damage;
#[cfg(feature = "f45_on_situation_change")]
mod f45_on_situation_change;
#[cfg(feature = "f50_on_shield_collision")]
mod f50_on_shield_collision;
#[cfg(feature = "f53_on_reflector_collision")]
mod f53_on_reflector_collision;
#[cfg(feature = "f66_on_grabbed")]
mod f66_on_grabbed;
#[cfg(feature = "f68_f101_on_damage_check_can_transition_status")]
mod f68_f101_on_damage_check_can_transition_status;
#[cfg(feature = "f72_on_add_damage")]
mod f72_on_add_damage;
#[cfg(feature = "f100_on_kill")]
mod f100_on_kill;
#[cfg(feature = "f128_f129_f130_battle_events")]
mod f128_f129_f130_battle_events;
#[cfg(feature = "f134_get_body_reflector_param")]
mod f134_get_body_reflector_param;
#[cfg(feature = "f137_check_damage_reaction")]
mod f137_check_damage_reaction;
#[cfg(feature = "f144_on_request_hit_effect")]
mod f144_on_request_hit_effect;
#[cfg(feature = "w06_w29_on_generate_setup_on_attack_hit")]
mod w06_w29_on_generate_setup_on_attack_hit;
#[cfg(feature = "w07_w17_on_generate_activate_on_frame")]
mod w07_w17_on_generate_activate_on_frame;
#[cfg(feature = "w09_on_remove")]
mod w09_on_remove;
#[cfg(feature = "w22_on_attack")]
mod w22_on_attack;
#[cfg(feature = "w29_on_attack_hit")]
mod w29_on_attack_hit;
#[cfg(feature = "w30_w31_on_reflect_apply_reflect_speed_life")]
mod w30_w31_on_reflect_apply_reflect_speed_life;
#[cfg(feature = "w32_on_reflect_turn")]
mod w32_on_reflect_turn;
#[cfg(feature = "w37_on_damage_hit")]
mod w37_on_damage_hit;
#[cfg(feature = "w58_is_pocketable")]
mod w58_is_pocketable;
#[cfg(feature = "w91_check_instant_death")]
mod w91_check_instant_death;
#[cfg(feature = "w96_on_request_hit_effect")]
mod w96_on_request_hit_effect;

#[skyline::main(name = "fun_with_vtables")]
pub fn main() {
    #[cfg(feature = "f21_f23_on_pause_on_unpause")]
    f21_f23_on_pause_on_unpause::install();
    #[cfg(feature = "f36_f68_on_attack_on_damage")]
    f36_f68_on_attack_on_damage::install();
    #[cfg(feature = "f45_on_situation_change")]
    f45_on_situation_change::install();
    #[cfg(feature = "f50_on_shield_collision")]
    f50_on_shield_collision::install();
    #[cfg(feature = "f53_on_reflector_collision")]
    f53_on_reflector_collision::install();
    #[cfg(feature = "f66_on_grabbed")]
    f66_on_grabbed::install();
    #[cfg(feature = "f68_f101_on_damage_check_can_transition_status")]
    f68_f101_on_damage_check_can_transition_status::install();
    #[cfg(feature = "f72_on_add_damage")]
    f72_on_add_damage::install();
    #[cfg(feature = "f100_on_kill")]
    f100_on_kill::install();
    #[cfg(feature = "f128_f129_f130_battle_events")]
    f128_f129_f130_battle_events::install();
    #[cfg(feature = "f134_get_body_reflector_param")]
    f134_get_body_reflector_param::install();
    #[cfg(feature = "f137_check_damage_reaction")]
    f137_check_damage_reaction::install();
    #[cfg(feature = "f144_on_request_hit_effect")]
    f144_on_request_hit_effect::install();
    #[cfg(feature = "w06_w29_on_generate_setup_on_attack_hit")]
    w06_w29_on_generate_setup_on_attack_hit::install();
    #[cfg(feature = "w07_w17_on_generate_activate_on_frame")]
    w07_w17_on_generate_activate_on_frame::install();
    #[cfg(feature = "w09_on_remove")]
    w09_on_remove::install();
    #[cfg(feature = "w22_on_attack")]
    w22_on_attack::install();
    #[cfg(feature = "w29_on_attack_hit")]
    w29_on_attack_hit::install();
    #[cfg(feature = "w30_w31_on_reflect_apply_reflect_speed_life")]
    w30_w31_on_reflect_apply_reflect_speed_life::install();
    #[cfg(feature = "w32_on_reflect_turn")]
    w32_on_reflect_turn::install();
    #[cfg(feature = "w37_on_damage_hit")]
    w37_on_damage_hit::install();
    #[cfg(feature = "w58_is_pocketable")]
    w58_is_pocketable::install();
    #[cfg(feature = "w91_check_instant_death")]
    w91_check_instant_death::install();
    #[cfg(feature = "w96_on_request_hit_effect")]
    w96_on_request_hit_effect::install();
}
