use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Impetuous Protege", "Partner with Impetuous Protege (When this creature enters, target player may put Impetuous Protege into their hand from their library, then shuffle.)"),
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::PROUD_MENTOR
};
