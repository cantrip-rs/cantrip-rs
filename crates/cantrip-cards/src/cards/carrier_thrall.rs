use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Eldrazi Scion creature token" (CR 111.1, 111.4): the token has "Sacrifice this token: Add {C}."
/// (CR 605.1a), its mana ability being the shared Scion definition's. This creature dies (CR 700.4) and the trigger looks back at it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_eldrazi_scions::<1>,
        "When this creature dies, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::CARRIER_THRALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
