use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Tap up to four target creatures." (CR 115.1b, 701.26a): each target still legal as the spell resolves is tapped (CR 608.2b).
/// "When you cycle this card, you may tap target creature." is the cycling trigger, which asks its controller whether to tap.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 4)], effects::tap_targets),
    abilities: &[
        triggers::cycling(mana("{1}{U}"), "Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::may_tap_target, "When you cycle this card, you may tap target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::CHOKING_TETHERS
};
