use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, choose::may_cast_instant_or_sorcery_from_hand_free, "When this creature enters, if tribute wasn't paid, you may cast an instant or sorcery spell from your hand without paying its mana cost.")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<2>),
    labels: tribute::LABELS,
    ..oracle::ORACLE_OF_BONES
};
