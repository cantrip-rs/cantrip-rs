use cantrip_api::*;
use cantrip_mechanics::{offering, statics, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(filters::artifact)),
    labels: &["Cast without offering", "Artifact offering: Sacrifice an artifact"],
    statics: &[static_ability(
        Layer::Ability,
        statics::creatures_attacking_your_opponents,
        statics::have_double_strike,
        "Creatures attacking your opponents have double strike.",
    )],
    ..oracle::BLAST_FURNACE_HELLKITE
};
