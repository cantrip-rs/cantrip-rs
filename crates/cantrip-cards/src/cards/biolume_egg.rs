use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(2, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>),
        effects::this_cant_be_blocked_this_turn,
        "Sacrifice two Islands: This creature can't be blocked this turn.",
    )],
    ..oracle::BIOLUME_SERPENT
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_two, "When this creature enters, scry 2."),
        triggered(
            triggers::YOU_SACRIFICE_THIS,
            delayed::at_next_end_step_about_what_it_became::<0>,
            "When you sacrifice this creature, return it to the battlefield transformed under its owner's control at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(
        delayed::return_carried_transformed::<true>,
        "Return it to the battlefield transformed under its owner's control at the beginning of the next end step.",
    )],
    back: Some(&BACK),
    ..oracle::BIOLUME_EGG
};
