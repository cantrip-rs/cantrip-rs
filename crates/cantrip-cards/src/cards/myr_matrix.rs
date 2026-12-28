use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}"),
        |g, item| tokens::create(g, item.controller, &tokens::MYR, 1).map(drop),
        "{5}: Create a 1/1 colorless Myr artifact creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Myr) }>,
        statics::plus_pt::<1, 1>,
        "Myr creatures get +1/+1.",
    )],
    ..oracle::MYR_MATRIX
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
