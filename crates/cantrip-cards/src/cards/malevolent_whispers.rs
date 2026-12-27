use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains haste until end of turn." (CR
/// 613.1b, 611.2a, 702.10): three sentences, the +2/+0 and the haste one instruction together (CR 608.2c). A target no longer
/// legal, and nothing happens (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::gain_control_untap_pump_and_haste_until_end_of_turn::<2>),
    madness: Some(mana("{3}{R}")),
    ..oracle::MALEVOLENT_WHISPERS
};
