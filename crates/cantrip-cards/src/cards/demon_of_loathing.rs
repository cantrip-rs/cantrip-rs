use cantrip_api::*;
use cantrip_mechanics::{card_types, effects};
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice" (CR 603.2, 701.21a):
/// the damaged player chooses among the creatures they control.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
        "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.",
    )],
    ..oracle::DEMON_OF_LOATHING
};
