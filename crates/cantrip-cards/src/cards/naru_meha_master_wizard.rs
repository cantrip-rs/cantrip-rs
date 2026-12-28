use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{copy, lands, targets, triggers};
use cantrip_oracle as oracle;

/// Flash is from the oracle. "When Naru Meha enters, copy target instant or sorcery spell you control. You may choose new targets
/// for the copy." (CR 707.10, 707.10c, 603.6a) and "Other Wizards you control get +1/+1." (CR 613.4c, layer 7c). The copy is made
/// by `copy::copy_target_spell`, which asks for new targets for the copy, and the target is a spell you control (CR 115.1).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>,
        plus_pt::<1, 1>,
        "Other Wizards you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        copy::copy_target_spell,
        "When Naru Meha enters, copy target instant or sorcery spell you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL])],
    ..oracle::NARU_MEHA_MASTER_WIZARD
};
