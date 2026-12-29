use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target creature with flying gets -1/-1 until end of turn." (CR 602.2, 611.2a, 702.9): the tap is the cost, so the Archer
/// taps itself as the ability is put on the stack, and the -1/-1 is to a creature with flying as the ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<-1, -1>, "{T}: Target creature with flying gets -1/-1 until end of turn.")
        .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::SKYSHROUD_ARCHER
};
