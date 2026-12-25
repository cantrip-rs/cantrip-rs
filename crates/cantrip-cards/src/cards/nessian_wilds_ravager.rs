use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, fight::may_have_this_fight_first_target, "When this creature enters, if tribute wasn't paid, you may have this creature fight another target creature. (Each deals damage equal to its power to the other.)")
        .targets(&[targets::OTHER_CREATURE])
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<6>),
    labels: tribute::LABELS,
    ..oracle::NESSIAN_WILDS_RAVAGER
};
