use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Blood Chalice \u{2014} Whenever another creature you control dies, this creature deals 1 damage to any target." (CR 700.4, 603.10a):
        // the Priest is the source of the damage, and it is not one of "another" creature.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE }>),
            effects::damage_first_target::<1>,
            "Blood Chalice \u{2014} Whenever another creature you control dies, this creature deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::SANGUINARY_PRIEST
};
