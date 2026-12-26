use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 3/3 green Elephant creature token." (CR 111.1): `tokens::create_a_3_3_elephant`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_3_3_elephant),
    ways: &[flashback::way(cost("{3}{G}"), "Flashback {3}{G}")],
    ..oracle::CALL_OF_THE_HERD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEPHANT_3_3];
