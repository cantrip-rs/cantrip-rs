use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{effects, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Humans you control get +1/+1." (CR 613.1f, 613.4c): a layer 7c effect over the Humans you control.
/// "{2}, Tap two untapped Humans you control: Tap target creature an opponent controls." (CR 602.2b, 118.3, 115.1): the two Humans
/// are tapped as part of the cost, and the source itself is not a Human, so it never pays for itself.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_of_subtype::<{ lands::sub(Subtype::Human) }>,
        plus_pt::<1, 1>,
        "Humans you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{2}").and(Cost::tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Human) }>)),
        effects::tap_targets,
        "{2}, Tap two untapped Humans you control: Tap target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SANCTUARY_LOCKDOWN
};
