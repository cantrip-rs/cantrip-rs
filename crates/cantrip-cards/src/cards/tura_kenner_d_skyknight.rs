use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, create a 1/1 white Soldier creature token." (CR 603.2, 111.1) The trigger
/// goes on the stack above the spell (CR 603.3) and, once there, resolves whether or not the spell is countered (CR 113.7a); a copy is not cast (CR 707.10).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        tokens::create_soldiers::<1>,
        "Whenever you cast an instant or sorcery spell, create a 1/1 white Soldier creature token.",
    )],
    ..oracle::TURA_KENNER_D_SKYKNIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
