use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, put a deathtouch counter on target creature you control." (CR 122.1b, 702.29a): a deathtouch counter is a
/// keyword counter, and the creature has deathtouch while it has the counter. The target is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{B}"), "Cycling {2}{B} ({2}{B}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::put_counters_on_target::<{ CounterKind::Deathtouch as usize }, 1>,
            "When you cycle this card, put a deathtouch counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::VOID_BECKONER
};
