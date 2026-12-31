use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Human you control enters, this enchantment deals 1 damage to any target." (CR 603.2, 120.3, 115.1): the damage is
/// dealt by this enchantment, and the target is chosen when the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
        effects::damage_first_target::<1>,
        "Whenever a Human you control enters, this enchantment deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::VIGILANTE_JUSTICE
};
