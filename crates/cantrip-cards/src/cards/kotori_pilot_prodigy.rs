use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, your_of_subtype};
use cantrip_mechanics::{crew, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Vehicles you control have crew 2." (CR 702.122a, 613.1f): beside any crew ability the Vehicle has already.
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Vehicle) }>, grant_delayed_ability, "Vehicles you control have crew 2.")],
    delayed: &[crew::crew(2, "Crew 2")],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink, Keyword::Vigilance]).0 }>,
        "At the beginning of combat on your turn, target artifact creature you control gains lifelink and vigilance until end of turn.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_YOU_CONTROL])],
    ..oracle::KOTORI_PILOT_PRODIGY
};
