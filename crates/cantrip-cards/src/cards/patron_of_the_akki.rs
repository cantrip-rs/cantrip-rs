use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Goblin) }>)),
    labels: &["Cast without offering", "Goblin offering: Sacrifice a Goblin"],
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::creatures_you_control_get::<2, 0>,
        "Whenever Patron of the Akki attacks, creatures you control get +2/+0 until end of turn.",
    )],
    ..oracle::PATRON_OF_THE_AKKI
};
