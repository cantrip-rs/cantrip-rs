use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{2}").and(part(&processors::PUT_OPPONENT_EXILED_CARD_INTO_GRAVEYARD, 1)),
        effects::loot,
        "{2}, Put a card an opponent owns from exile into that player's graveyard: Draw a card, then discard a card.",
    )],
    ..oracle::ORACLE_OF_DUST
};
