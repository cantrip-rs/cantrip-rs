use cantrip_api::*;
use cantrip_mechanics::{effects, lands, morph, targets};
use cantrip_oracle as oracle;

/// "Target Goblin creature gets +1/+0 until end of turn" (CR 611.2a): the target is any Goblin creature, its controller irrelevant.
/// Morph {R} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{R}")), "Morph {R}")],
    abilities: &[ability(
        cost("{1}{R}"),
        effects::target_creature_gets::<1, 0>,
        "{1}{R}: Target Goblin creature gets +1/+0 until end of turn.",
    )
    .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Goblin) }>)])],
    ..oracle::GOBLIN_TASKMASTER
};
