use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, history, triggers};
use cantrip_oracle as oracle;

/// Kuon's Essence, the flipped half (CR 710.1b): an enchantment, so it is not a creature and has no power or toughness.
pub static FLIPPED: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
        "At the beginning of each player's upkeep, that player sacrifices a creature of their choice.",
    )],
    ..oracle::KUONS_ESSENCE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::flip_self,
        "At the beginning of the end step, if three or more creatures died this turn, flip Kuon.",
    )
    .condition(history::n_or_more_creatures_died_this_turn::<3>)],
    flip: Some(&FLIPPED),
    ..oracle::KUON_OGRE_ASCENDANT
};
