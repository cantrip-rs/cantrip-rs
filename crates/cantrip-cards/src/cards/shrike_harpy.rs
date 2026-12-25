use cantrip_api::*;
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, target_player_sacrifices_a_creature, "When this creature enters, if tribute wasn't paid, target opponent sacrifices a creature of their choice.")
        .targets(&[targets::OPPONENT])
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<2>),
    labels: tribute::LABELS,
    ..oracle::SHRIKE_HARPY
};
