use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::gain_control_of_target, "When this creature enters, if tribute wasn't paid, gain control of target creature.")
        .targets(&[targets::CREATURE])
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<3>),
    labels: tribute::LABELS,
    ..oracle::SIREN_OF_THE_FANGED_COAST
};
