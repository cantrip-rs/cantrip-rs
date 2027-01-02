use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}"), tokens::create_a_soldier, "{2}{W}: Create a 1/1 white Soldier creature token.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Soldier) }>,
        statics::have_vigilance,
        "Soldier creatures have vigilance.",
    )],
    ..oracle::MOBILIZATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
