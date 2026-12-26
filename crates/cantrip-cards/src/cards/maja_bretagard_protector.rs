use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        tokens::create_a_human_warrior,
        "Landfall \u{2014} Whenever a land you control enters, create a 1/1 white Human Warrior creature token.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1.",
    )],
    ..oracle::MAJA_BRETAGARD_PROTECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_WARRIOR_1_1_WHITE];
