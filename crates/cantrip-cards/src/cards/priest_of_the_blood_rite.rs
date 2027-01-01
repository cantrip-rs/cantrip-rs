use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 5/5 black Demon creature token with flying." (CR 111.1) "At the beginning of your
/// upkeep, you lose 2 life." (CR 603.2, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_demon, "When this creature enters, create a 5/5 black Demon creature token with flying."),
        triggered(triggers::YOUR_UPKEEP, effects::you_lose_life::<2>, "At the beginning of your upkeep, you lose 2 life."),
    ],
    ..oracle::PRIEST_OF_THE_BLOOD_RITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];
