use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, choose::may_tap_or_untap_its_target, "When you cycle this card, you may tap or untap target permanent.").targets(&[targets::PERMANENT]),
        triggered(triggers::THIS_DIES, choose::may_tap_or_untap_its_target, "When this creature dies, you may tap or untap target permanent.").targets(&[targets::PERMANENT]),
    ],
    ..oracle::ESPER_SOJOURNERS
};
