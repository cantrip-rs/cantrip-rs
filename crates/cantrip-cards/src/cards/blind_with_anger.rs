use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap target nonlegendary creature and gain control of it until end of turn. That creature gains haste until end of turn."
/// (CR 613.1b, 611.2a, 702.10, 205.4a): untapped first, still under its old controller's control (CR 608.2c), then taken; the
/// target must be a nonlegendary creature (CR 115.1). The effect is `effects::untap_gain_control_and_haste_until_end_of_turn`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLEGENDARY_CREATURE], effects::untap_gain_control_and_haste_until_end_of_turn),
    ..oracle::BLIND_WITH_ANGER
};
