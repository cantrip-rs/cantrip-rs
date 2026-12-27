use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, morph, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice" (CR 603.2, 701.21a):
/// the damaged player chooses among the creatures they control. Morph {3}{B}{B} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}{B}")), "Morph {3}{B}{B}")],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
        "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.",
    )],
    ..oracle::CABAL_EXECUTIONER
};
