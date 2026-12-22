use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Martyrdom \u{2014} When this creature dies, you gain 2 life and draw two cards." Miracle {W}{B} (CR 702.94a) is the core's:
/// the first card drawn in a turn may be cast for it. The trigger looks back at the creature as it died (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::gain_life_then_draw::<2, 2>,
        "Martyrdom \u{2014} When this creature dies, you gain 2 life and draw two cards.",
    )],
    miracle: Some(mana("{W}{B}")),
    ..oracle::SISTER_REPENTIA
};
