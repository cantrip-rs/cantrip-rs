use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may sacrifice a creature. When you do, this creature deals 2 damage to target opponent or
/// planeswalker." The sacrifice is the shared `effects::may_sacrifice_a_creature_when_you_do` (CR 701.21a, 603.12): the creature may be
/// Fireblade Artist itself, and the reflexive trigger is only put on the stack if a creature was sacrificed.
///
/// The `delayed` ability is that reflexive trigger. Its damage comes from Fireblade Artist (CR 120.3), as it last existed if the
/// sacrifice took it away (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::may_sacrifice_a_creature_when_you_do,
        "At the beginning of your upkeep, you may sacrifice a creature. When you do, this creature deals 2 damage to target opponent or planeswalker.",
    )],
    delayed: &[delayed_trigger(
        effects::damage_first_target::<2>,
        "When you do, this creature deals 2 damage to target opponent or planeswalker.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::FIREBLADE_ARTIST
};
