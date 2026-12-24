use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// Overloaded Mage-Ring: "{1}, {T}, Sacrifice this artifact: Copy target spell you control. You may choose new targets for the
/// copy." (CR 707.10, 707.10c). The {T} and the sacrifice are costs (CR 602.2b); a permanent spell's copy becomes a token (CR 707.10a).
pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(SACRIFICE_THIS),
        copy::copy_target_spell,
        "{1}, {T}, Sacrifice this artifact: Copy target spell you control. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)",
    )
    .targets(&[targets::SPELL_YOU_CONTROL])],
    ..oracle::OVERLOADED_MAGE_RING
};

/// "When this Siege enters, draw three cards, then discard a card." (CR 121.1, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::draw_then_discard::<3, 1>,
        "When this Siege enters, draw three cards, then discard a card.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_VRYN
};
