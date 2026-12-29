use cantrip_api::*;
use cantrip_mechanics::{effects, lands, morph, targets};
use cantrip_oracle as oracle;

/// "Target Beast creature" (CR 115.1).
const BEAST_CREATURE: TargetSpec = target(targets::creature_of_subtype::<{ lands::sub(Subtype::Beast) }>);

/// "{2}{G}: Target Beast creature gets +1/+1 until end of turn." (CR 611.2a). Morph {1}{G}{G} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{G}{G}")), "Morph {1}{G}{G}")],
    abilities: &[ability(
        Cost::mana(mana("{2}{G}")),
        effects::target_creature_gets::<1, 1>,
        "{2}{G}: Target Beast creature gets +1/+1 until end of turn.",
    )
    .targets(&[BEAST_CREATURE])],
    ..oracle::SNARLING_UNDORAK
};
