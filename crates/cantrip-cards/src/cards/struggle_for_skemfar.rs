use cantrip_api::*;
use cantrip_mechanics::{fight, foretell, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then that creature fights up to one target creature you don't control"
/// (CR 122.1, 701.14): the counter comes first, so the fight is with the power it gives (CR 608.2c). The second target is optional;
/// with it absent or gone, only the counter is put on (CR 701.14b). Foretell {G} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()],
        fight::plus_one_counters_on_first_target_then_it_fights_second::<1>,
    ),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{G}")),
    ..oracle::STRUGGLE_FOR_SKEMFAR
};
