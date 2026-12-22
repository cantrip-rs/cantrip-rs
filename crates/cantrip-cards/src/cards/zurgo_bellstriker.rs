use cantrip_api::*;
use cantrip_mechanics::{combat, dash};
use cantrip_oracle as oracle;

/// "Zurgo can't block creatures with power 2 or greater" (CR 509.1b): as the source, a blocker, would block an attacker of power
/// 2 or more (`this_cant_block_power_two_or_greater`). Ironclaw Orcs prints it.
pub static CARD: CardDef = CardDef {
    block_rules: &[combat::this_cant_block_power_two_or_greater],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{1}{R}"), "Dash {1}{R}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::ZURGO_BELLSTRIKER
};
