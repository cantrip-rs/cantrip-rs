use cantrip_api::*;
use cantrip_mechanics::tokens::{self, FIREBENDING_SOLDIER};
use cantrip_mechanics::triggers::{SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN, THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_firebending_soldier, "When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1."),
        triggered(
            SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
            tokens::create_a_firebending_soldier,
            "Whenever you cast a spell during an opponent's turn, create a 2/2 red Soldier creature token with firebending 1.",
        ),
    ],
    ..oracle::FIRE_NATION_OCCUPATION
};

pub static EXTRA: &[&CardDef] = &[&FIREBENDING_SOLDIER];
