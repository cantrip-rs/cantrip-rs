use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::{self, ward};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature. It can't be blocked this turn."
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::permanent(g, item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
        g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<4>("Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {4}.)"),
        // One ability (CR 603.6a, 700.7): this creature whatever it is as it enters, or another artifact you control.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ARTIFACT }>),
            grow,
            "Whenever this creature or another artifact you control enters, put a +1/+1 counter on this creature. It can't be blocked this turn.",
        ),
    ],
    ..oracle::KAPPA_CANNONEER
};
