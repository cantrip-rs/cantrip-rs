use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, put three -1/-1 counters on target creature you control." and "{T}, Remove a -1/-1 counter
/// from this creature: Add one mana of any color." (CR 605.1a, 118.3: the cost needs a -1/-1 counter on it).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::minus_one_counters_on_target::<3>,
            "When this creature enters, put three -1/-1 counters on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        mana_ability(
            TAP.and(remove_counters(CounterKind::MinusOne, 1)),
            add_any_color(1),
            "{T}, Remove a -1/-1 counter from this creature: Add one mana of any color.",
        ),
    ],
    ..oracle::CHANNELER_INITIATE
};
