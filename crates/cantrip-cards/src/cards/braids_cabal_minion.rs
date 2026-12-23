use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Artifact, CardType::Creature, CardType::Land]) }>,
        "At the beginning of each player's upkeep, that player sacrifices an artifact, creature, or land of their choice.",
    )],
    ..oracle::BRAIDS_CABAL_MINION
};
