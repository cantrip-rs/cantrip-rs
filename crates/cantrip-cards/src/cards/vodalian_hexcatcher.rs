use cantrip_api::*;
use cantrip_mechanics::{behold, effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Merfolk" (CR 701.21a): any Merfolk permanent you control, this creature included, so it can be sacrificed to its own
/// ability. "Other Merfolk you control get +1/+1" (CR 613.4c): this card prints no creature word, so a Merfolk permanent that only
/// becomes a creature is covered too.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::sacrifice(1, behold::merfolk),
        effects::counter_first_target_unless_pays::<1>,
        "Sacrifice a Merfolk: Counter target noncreature spell unless its controller pays {1}.",
    )
    .targets(&[targets::NONCREATURE_SPELL])],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
        statics::plus_pt::<1, 1>,
        "Other Merfolk you control get +1/+1.",
    )],
    ..oracle::VODALIAN_HEXCATCHER
};
