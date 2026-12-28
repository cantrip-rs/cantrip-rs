use cantrip_api::*;
use cantrip_mechanics::{effects, tokens::{self, HUMAN}, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_one, "When this creature enters, scry 1."),
        ability(EXILE_THIS, tokens::create_humans::<1>, "Exile this creature: Create a 1/1 white Human creature token."),
    ],
    ..oracle::INQUISITIVE_PUPPET
};

pub static EXTRA: &[&CardDef] = &[&HUMAN];
