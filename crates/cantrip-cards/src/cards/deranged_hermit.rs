use cantrip_api::*;
use cantrip_mechanics::{echo, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{3}{G}{G}"), "Echo {3}{G}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, |g, item| tokens::create(g, item.controller, &tokens::SQUIRREL, 4).map(drop), "When this creature enters, create four 1/1 green Squirrel creature tokens."),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Squirrel) }>,
        statics::plus_pt::<1, 1>,
        "Squirrel creatures get +1/+1.",
    )],
    ..oracle::DERANGED_HERMIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
