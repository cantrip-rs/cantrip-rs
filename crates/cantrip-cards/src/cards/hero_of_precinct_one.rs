use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::MULTICOLORED_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a multicolored spell, create a 1/1 white Human creature token." (CR 105.2b, 603.2, 111.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        MULTICOLORED_SPELL_YOU_CAST,
        tokens::create_humans::<1>,
        "Whenever you cast a multicolored spell, create a 1/1 white Human creature token.",
    )],
    ..oracle::HERO_OF_PRECINCT_ONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
