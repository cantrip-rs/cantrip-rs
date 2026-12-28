use cantrip_api::*;
use cantrip_mechanics::{copy, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "{1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may choose new targets for the copy." (CR
/// 602.2, 118.3, 115.1, 707.10, 707.10c): the two tapped Wizards are a cost paid as the ability is activated, and the copy is made from the
/// targeted spell with new targets chosen (`copy::copy_target_spell`). The Wizards may include this creature itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>)),
        copy::copy_target_spell,
        "{1}{U}, Tap two untapped Wizards you control: Copy target instant or sorcery spell. You may choose new targets for the copy.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    ..oracle::SIGIL_TRACER
};
