use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The nightbound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        tokens::create_insects::<2>,
        "Whenever this creature enters or attacks, create two 1/1 green Insect creature tokens.",
    )],
    ..oracle::INFESTED_WEREWOLF
};

/// The daybound face. Daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        tokens::create_insects::<1>,
        "Whenever this creature enters or attacks, create a 1/1 green Insect creature token.",
    )],
    back: Some(&BACK),
    ..oracle::INFESTATION_EXPERT
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
