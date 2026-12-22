use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 3/3 green Elephant creature token." (CR 111.1, 111.4).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_3_3_elephant),
    rebound: true,
    ..oracle::TRUMPETING_HERD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEPHANT_3_3];
