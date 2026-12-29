use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Channel \u{2014} {3}{U}, Discard this card: Tap up to two target creatures you don't control. Those creatures don't untap during
/// their controller's next untap step." (CR 602.1, 701.26a, 502.3, 611.2a): an activated ability of the card in hand, not a spell; the
/// card is discarded as the cost. `effects::tap_and_keep_tapped` taps the targets still legal and holds each through its
/// controller's next untap step; with no target chosen it does nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}").and(DISCARD_THIS),
        effects::tap_and_keep_tapped,
        "Channel \u{2014} {3}{U}, Discard this card: Tap up to two target creatures you don't control. Those creatures don't untap during their controller's next untap step.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.between(0, 2)])
    .from(ZoneKind::Hand)],
    ..oracle::SAIBA_TRESPASSERS
};
