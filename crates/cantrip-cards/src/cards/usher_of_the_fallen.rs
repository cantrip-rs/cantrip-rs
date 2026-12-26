use cantrip_api::*;
use cantrip_mechanics::{boast, tokens};
use cantrip_oracle as oracle;

/// "Boast — {1}{W}: Create a 1/1 white Human Warrior creature token." (Activate only if this creature attacked this turn and only
/// once each turn.) The timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{W}: Create a 1/1 white Human Warrior creature token. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{W}"),
        &[],
        tokens::create_a_human_warrior,
    )],
    ..oracle::USHER_OF_THE_FALLEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_WARRIOR_1_1_WHITE];
