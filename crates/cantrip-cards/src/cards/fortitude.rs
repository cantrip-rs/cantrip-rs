use cantrip_api::*;
use cantrip_mechanics::{effects, lands, regenerate, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>),
            regenerate::enchanted_creature,
            "Sacrifice a Forest: Regenerate enchanted creature.",
        ),
        triggered(THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::FORTITUDE
};
