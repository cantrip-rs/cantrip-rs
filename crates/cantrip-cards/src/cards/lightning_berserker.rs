use cantrip_api::*;
use cantrip_mechanics::{dash, effects};
use cantrip_oracle as oracle;

/// "{R}: This creature gets +1/+0 until end of turn." (CR 613.4c, 611.2a) and "Dash {R}" (CR 702.109a): cast from the hand for
/// {R}, it gains haste, and it is returned to its owner's hand at the beginning of the next end step.
pub static CARD: CardDef = CardDef {
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{R}"), "Dash {R}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    abilities: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    ..oracle::LIGHTNING_BERSERKER
};
