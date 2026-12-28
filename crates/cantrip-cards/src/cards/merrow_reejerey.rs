use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{choose, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Other Merfolk creatures you control get +1/+1." (CR 613.4c, 205.3m): every other permanent that is a creature and a Merfolk
/// under the Reejerey's controller's control, read as the earlier layers left it.
const LORD: &str = "Other Merfolk creatures you control get +1/+1.";

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Merfolk) }>),
        choose::may_tap_or_untap_its_target,
        "Whenever you cast a Merfolk spell, you may tap or untap target permanent.",
    )
    .targets(&[targets::PERMANENT])],
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
        plus_pt::<1, 1>,
        LORD,
    )],
    ..oracle::MERROW_REEJEREY
};
