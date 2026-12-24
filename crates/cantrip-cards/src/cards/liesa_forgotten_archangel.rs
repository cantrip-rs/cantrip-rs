use cantrip_api::*;
use cantrip_mechanics::{delayed, replacements::OPPONENTS_CREATURES_EXILED_INSTEAD_OF_DYING, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        delayed::at_next_end_step_about_what_it_became::<0>,
        "Whenever another nontoken creature you control dies, return that card to its owner's hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return that card to its owner's hand.")],
    replacements: &[OPPONENTS_CREATURES_EXILED_INSTEAD_OF_DYING],
    ..oracle::LIESA_FORGOTTEN_ARCHANGEL
};
