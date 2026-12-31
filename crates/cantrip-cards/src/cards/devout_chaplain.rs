use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "{T}, Tap two untapped Humans you control: Exile target artifact or enchantment." (CR 118.3, 115.1, 608.2c): the {T} symbol taps
/// the Chaplain itself, so it is not one of the two Humans (CR 602.2b). Two Humans that are already tapped do not count, nor does a
/// creature of another type. The target may be an artifact or an enchantment under any player's control.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(Cost::tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Human) }>)),
        effects::exile_first_target,
        "{T}, Tap two untapped Humans you control: Exile target artifact or enchantment.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    ..oracle::DEVOUT_CHAPLAIN
};
