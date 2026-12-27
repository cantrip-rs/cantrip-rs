use cantrip_api::*;
use cantrip_mechanics::{behold, effects, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>,
        statics::plus_pt::<1, 1>,
        "Other Goblins you control get +1/+1.",
    )],
    abilities: &[ability(sacrifice(1, behold::goblin), effects::destroy_first_target, "Sacrifice a Goblin: Destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::GOBLIN_TRASHMASTER
};
