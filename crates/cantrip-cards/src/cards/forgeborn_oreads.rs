use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, this creature deals 1 damage to any target."
    // (CR 603.6a, 700.7, 120.3)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::damage_first_target::<1>,
        "Constellation — Whenever this creature or another enchantment you control enters, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FORGEBORN_OREADS
};
