use cantrip_api::*;
use cantrip_mechanics::{boast, effects};
use cantrip_oracle as oracle;

/// "Boast — {2}{R}: This creature gets +2/+0 until end of turn." (Activate only if this creature attacked this turn and
/// only once each turn.) The pump is `this_gets`, as Bold Impaler's and Igneous Cur's are; the boast timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {2}{R}: This creature gets +2/+0 until end of turn. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{2}{R}"),
        &[],
        effects::this_gets::<2, 0>,
    )],
    ..oracle::FEARLESS_PUP
};
