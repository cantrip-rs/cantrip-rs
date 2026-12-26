use cantrip_api::*;
use cantrip_mechanics::{effects, lands, morph, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::sacrifice(2, targets::filters::land_type::<{ lands::sub(Subtype::Mountain) }>), "Morph\u{2014}Sacrifice two Mountains.")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        effects::damage_divided_among_targets,
        "When this creature is turned face up, it deals 3 damage divided as you choose among one, two, or three target creatures.",
    )
    .targets(&[targets::CREATURE.between(1, 3)])
    .divide(Divide { total: 3, reads: None })],
    ..oracle::SKIRK_VOLCANIST
};
