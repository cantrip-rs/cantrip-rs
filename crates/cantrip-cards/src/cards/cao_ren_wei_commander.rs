use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_lose_life::<3>, "When Cao Ren enters, you lose 3 life."),
    ],
    ..oracle::CAO_REN_WEI_COMMANDER
};
