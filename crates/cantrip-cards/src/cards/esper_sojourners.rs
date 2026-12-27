use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card and when this creature dies, you may tap or untap target permanent." Two triggered abilities of one effect
/// (CR 603.1), as the other Sojourners: as it resolves its controller chooses Tap, Untap or Do nothing (CR 608.2d, 701.26).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, tap_or_untap, "When you cycle this card, you may tap or untap target permanent.").targets(&[targets::PERMANENT]),
        triggered(triggers::THIS_DIES, tap_or_untap, "When this creature dies, you may tap or untap target permanent.").targets(&[targets::PERMANENT]),
    ],
    ..oracle::ESPER_SOJOURNERS
};
