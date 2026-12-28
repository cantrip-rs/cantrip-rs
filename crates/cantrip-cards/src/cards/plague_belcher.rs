use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// Menace is in the content JSON. "When this creature enters, put two -1/-1 counters on target creature you control." (CR 122.1a);
/// "Whenever another Zombie you control dies, each opponent loses 1 life." (CR 603.10a, 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::minus_one_counters_on_target::<2>,
            "When this creature enters, put two -1/-1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Zombie) }>),
            effects::each_opponent_loses_1_life,
            "Whenever another Zombie you control dies, each opponent loses 1 life.",
        ),
    ],
    ..oracle::PLAGUE_BELCHER
};
