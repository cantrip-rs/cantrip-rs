use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// Belenon War Anthem: "Creatures you control get +1/+1." (CR 613.4c)
pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures,
        statics::plus_pt::<1, 1>,
        "Creatures you control get +1/+1.",
    )],
    ..oracle::BELENON_WAR_ANTHEM
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| tokens::create(g, item.controller, &tokens::KNIGHT_WHITE_BLUE, 1).map(|_| ()),
        "When this Siege enters, create a 2/2 white and blue Knight creature token with vigilance.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_BELENON
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT_WHITE_BLUE];
