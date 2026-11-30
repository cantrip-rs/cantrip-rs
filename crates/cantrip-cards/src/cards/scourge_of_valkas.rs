use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever this creature or another Dragon you control enters" (CR 603.6a), Dragon read through this card's words (CR
        // 612): about the permanent that entered (`StackItem::subject`), which is "it", the source of the damage.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Dragon) }>),
            effects::subject_deals_damage_equal_to_dragons_you_control_to_target,
            "Whenever this creature or another Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.",
        )
        .targets(&[targets::ANY.labelled("Any target for the Dragon to deal damage to")]),
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::SCOURGE_OF_VALKAS
};
