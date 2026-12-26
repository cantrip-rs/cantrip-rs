use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_ENTERS_OR_LEAVES, effects::gain_life_amount::<2>, "When this creature enters or leaves the battlefield, you gain 2 life."),
    ],
    ..oracle::AVEN_RIFTWATCHER
};
