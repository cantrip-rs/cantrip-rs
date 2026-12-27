use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, put a lifelink counter on target creature you control." (CR 122.1b, 702.29a): a lifelink counter is a
/// keyword counter, and the creature has lifelink while it has the counter. The target is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{1}{W}"), "Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::put_counters_on_target::<{ CounterKind::Lifelink as usize }, 1>,
            "When you cycle this card, put a lifelink counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SPLENDOR_MARE
};
