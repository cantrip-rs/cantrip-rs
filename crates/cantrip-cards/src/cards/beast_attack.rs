use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 4/4 green Beast creature token." (CR 111.1): `tokens::create_a_4_4_beast`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_4_4_beast),
    ways: &[flashback::way(cost("{2}{G}{G}{G}"), "Flashback {2}{G}{G}{G}")],
    ..oracle::BEAST_ATTACK
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];
