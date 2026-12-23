use cantrip_api::*;
use cantrip_mechanics::{boast, effects, targets};
use cantrip_oracle as oracle;

/// "Boast — {1}{W}: Tap target creature." (Activate only if this creature attacked this turn and only once each turn.) The tap is
/// Cephalid Retainer's `tap_targets`; the timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{W}: Tap target creature. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{W}"),
        &[targets::CREATURE],
        effects::tap_targets,
    )],
    ..oracle::GOLDMAW_CHAMPION
};
