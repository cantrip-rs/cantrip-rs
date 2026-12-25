use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::{ATTACHED_PERMANENT_BECOMES_TAPPED, THIS_DIES}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Swamp) }>)),
    abilities: &[
        triggered(ATTACHED_PERMANENT_BECOMES_TAPPED, effects::destroy_the_land_that_became_tapped, "When enchanted land becomes tapped, destroy it."),
        triggered(THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    ..oracle::SPREADING_ALGAE
};
