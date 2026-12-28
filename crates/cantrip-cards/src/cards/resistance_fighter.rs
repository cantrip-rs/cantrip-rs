use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: ..." - no {T} in the cost, so the Fighter can pay it the turn it came under its controller's
/// control (CR 302.6), at any time its controller has priority (CR 117.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "Sacrifice this creature: Prevent all combat damage target creature would deal this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY
        .text("Prevent all combat damage target creature would deal this turn.")],
    ..oracle::RESISTANCE_FIGHTER
};
