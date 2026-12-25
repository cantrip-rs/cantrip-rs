use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, if tribute wasn't paid, destroy target noncreature permanent.")
        .targets(&[targets::NONCREATURE_PERMANENT])
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<3>),
    labels: tribute::LABELS,
    ..oracle::NESSIAN_DEMOLOK
};
