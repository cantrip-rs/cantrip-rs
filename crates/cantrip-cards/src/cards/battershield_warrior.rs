use cantrip_api::*;
use cantrip_mechanics::{boast, effects};
use cantrip_oracle as oracle;

/// "Boast — {1}{W}: Creatures you control get +1/+1 until end of turn." (Activate only if this creature attacked this turn
/// and only once each turn.) The team pump is Gerrard's Battle Cry's `creatures_you_control_get`; the boast timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{W}: Creatures you control get +1/+1 until end of turn. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{W}"),
        &[],
        effects::creatures_you_control_get::<1, 1>,
    )],
    ..oracle::BATTERSHIELD_WARRIOR
};
