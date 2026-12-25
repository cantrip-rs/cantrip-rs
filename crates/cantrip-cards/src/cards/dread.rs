use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_DEALS_DAMAGE_TO_YOU, effects::destroy_subject, "Whenever a creature deals damage to you, destroy it."),
        triggered(
            triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE,
            effects::shuffle_this_into_its_owners_library,
            "When Dread is put into a graveyard from anywhere, shuffle it into its owner's library.",
        ),
    ],
    ..oracle::DREAD
};
