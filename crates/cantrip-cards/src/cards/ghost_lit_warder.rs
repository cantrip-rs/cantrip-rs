use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}{U}, {T}: Counter target spell unless its controller pays {2}." (CR 118.12, 701.6): the tap ability is an activated
/// ability of the battlefield creature. "Channel — {3}{U}, Discard this card: Counter target spell unless its controller
/// pays {4}." (CR 602.1): the channel is an activated ability from the hand, not a spell.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}").and(TAP), effects::counter_first_target_unless_pays::<2>, "{3}{U}, {T}: Counter target spell unless its controller pays {2}.")
            .targets(&[targets::SPELL]),
        ability(cost("{3}{U}").and(DISCARD_THIS), effects::counter_first_target_unless_pays::<4>, "Channel \u{2014} {3}{U}, Discard this card: Counter target spell unless its controller pays {4}.")
            .targets(&[targets::SPELL])
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_WARDER
};
