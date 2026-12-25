use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::this_gains_haste, "When this creature enters, if tribute wasn't paid, it gains haste until end of turn.")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<3>),
    labels: tribute::LABELS,
    ..oracle::THUNDER_BRUTE
};
