use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, other_creatures_you_control};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Other creatures you control have haste." is a static ability in layer 6 (CR 613.1f, 702.10) that grants haste to the other
/// creatures its controller controls; Samut's own haste and its flash, double strike and vigilance are keywords on the card.
/// "{W}, {T}: Untap another target creature." (CR 602.2, 118.3, 701.26) pays {W} and taps Samut, then untaps the target,
/// which may be any creature other than Samut, under either player's control.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::untap_targets, "{W}, {T}: Untap another target creature.")
        .targets(&[targets::OTHER_CREATURE])],
    statics: &[static_ability(Layer::Ability, other_creatures_you_control, have_haste, "Other creatures you control have haste.")],
    ..oracle::SAMUT_VOICE_OF_DISSENT
};
