use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
        effects::gain_one_life,
        "Whenever a creature card is put into an opponent's graveyard from anywhere, you gain 1 life.",
    )],
    ..oracle::PROFANE_MEMENTO
};
