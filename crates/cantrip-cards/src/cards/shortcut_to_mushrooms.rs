use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, the_ring, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, the Ring tempts you." (CR 603.6a, 701.54).
/// "At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on target
/// creature you control." (CR 513.1, 603.4, 122.1, 608.2b): the condition is asked as the trigger would go on the stack and again as it
/// resolves (Disappear, `history::disappear`), and the counter goes on a creature you control chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, the_ring::the_ring_tempts_you, "When this enchantment enters, the Ring tempts you."),
        triggered(
            triggers::YOUR_END_STEP,
            effects::plus_one_counter_on_target,
            "At the beginning of your end step, if a permanent you controlled left the battlefield this turn, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .condition(history::disappear),
    ],
    ..oracle::SHORTCUT_TO_MUSHROOMS
};
