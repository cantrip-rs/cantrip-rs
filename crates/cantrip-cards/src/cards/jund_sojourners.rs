use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card and when this creature dies, you may have it deal 1 damage to any target." (CR 603.1, 120.3): two triggers,
/// one for cycling and one for dying, each asking its controller whether the creature deals its 1 damage to a chosen target.
/// Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{R}"), "Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::may_damage_first_target::<1>, "When you cycle this card, you may have it deal 1 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(triggers::THIS_DIES, effects::may_damage_first_target::<1>, "When this creature dies, you may have it deal 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::JUND_SOJOURNERS
};
