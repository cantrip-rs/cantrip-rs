use cantrip_api::*;
use cantrip_mechanics::{effects, megamorph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on another target creature you control" (CR 122.1), chosen when the trigger goes on the stack. Megamorph
/// {3}{G} (CR 702.37b): turned up it also gets its own +1/+1 counter, from the megamorph rule.
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{3}{G}")), "Megamorph {3}{G}")],
    abilities: &[triggered(
        THIS_TURNED_FACE_UP,
        effects::put_counters_on_target::<{ CounterKind::PlusOne as usize }, 1>,
        "When this creature is turned face up, put a +1/+1 counter on another target creature you control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::GUARDIAN_SHIELD_BEARER
};
