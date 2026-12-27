use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, put a flying counter on target creature you control." (CR 122.1b, 702.29a): a flying counter is a
/// keyword counter, so the creature has flying while it has the counter. The target is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::put_counters_on_target::<{ CounterKind::Flying as usize }, 1>,
            "When you cycle this card, put a flying counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::AVIAN_ODDITY
};
