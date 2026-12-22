use cantrip_api::*;
use cantrip_mechanics::firebending;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        firebending::trigger::<1>("Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)"),
        ability(cost("{5}"), tokens::create_an_ally, "{5}: Create a 1/1 white Ally creature token."),
    ],
    ..oracle::LOYAL_FIRE_SAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
