use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{self, SQUAD}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{2}")),
    abilities: &[
        SQUAD,
        triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "Grav-cannon — When this creature enters, destroy up to one target artifact or enchantment.")
            .targets(&[up_to_one(targets::ARTIFACT_OR_ENCHANTMENT.filter)]),
    ],
    ..oracle::SPACE_MARINE_DEVASTATOR
};
