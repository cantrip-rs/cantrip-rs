use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::damage_each_opponent_n::<5>, "When this creature enters, if tribute wasn't paid, this creature deals 5 damage to each opponent.")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<2>),
    labels: tribute::LABELS,
    ..oracle::PHARAGAX_GIANT
};
