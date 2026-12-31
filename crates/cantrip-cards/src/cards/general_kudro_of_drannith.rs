use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Human) }>,
        statics::plus_pt::<1, 1>,
        "Other Humans you control get +1/+1.",
    )],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Human) }>),
            effects::exile_first_target,
            "Whenever General Kudro or another Human you control enters, exile target card from an opponent's graveyard.",
        )
        .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD]),
        // "Sacrifice two Humans" (CR 701.21a): any two Human permanents you control, General Kudro among them.
        ability(
            cost("{2}").and(sacrifice(2, of_subtype::<{ lands::sub(Subtype::Human) }>)),
            effects::destroy_first_target,
            "{2}, Sacrifice two Humans: Destroy target creature with power 4 or greater.",
        )
        .targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER]),
    ],
    ..oracle::GENERAL_KUDRO_OF_DRANNITH
};
