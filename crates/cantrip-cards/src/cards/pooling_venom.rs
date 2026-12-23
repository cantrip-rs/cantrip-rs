use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ATTACHED_PERMANENT_BECOMES_TAPPED,
            effects::lose_life_subject_controller::<2>,
            "Whenever enchanted land becomes tapped, its controller loses 2 life.",
        ),
        ability(cost("{3}{B}"), attach::destroy_enchanted_land, "{3}{B}: Destroy enchanted land."),
    ],
    enchant: Some(targets::LAND),
    ..oracle::POOLING_VENOM
};
