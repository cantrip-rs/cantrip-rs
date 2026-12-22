use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever an enchantment you control enters, you may draw a card. If you do, discard a card." (CR 603.2, 603.6a):
/// the trigger looks at enchantments that enter under its controller's control, including ones that are other card types (CR 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        effects::may_draw_then_discard,
        "Constellation — Whenever an enchantment you control enters, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::SHOAL_KRAKEN
};
