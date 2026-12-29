use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose target creature you control. Whenever that creature deals combat damage to a player or planeswalker this turn, draw
/// that many cards." (CR 603.7b, 603.7d-e, 608.2b): a delayed triggered ability about the targeted creature, controlled by the
/// caster, who draws as many as the damage that was dealt, each time it deals it until the turn ends. A target that is no
/// longer legal leaves the spell unresolved.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], delayed::this_turn_watching_target_0),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_PLANESWALKER,
        effects::draw_that_many,
        "Whenever that creature deals combat damage to a player or planeswalker this turn, draw that many cards.",
    )
    .damage_amount()],
    ..oracle::HUNTERS_INSIGHT
};
