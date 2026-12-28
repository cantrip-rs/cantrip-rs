use cantrip_api::*;
use cantrip_mechanics::{delayed, dethrone, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[dethrone::OTHER_CREATURES_HAVE],
    abilities: &[
        dethrone::TRIGGER,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_a_plus_one_counter_dies),
            delayed::at_next_end_step_about_what_it_became::<1>,
            "Whenever a creature you control with a +1/+1 counter on it dies, return that card to the battlefield under your control at the beginning of the next end step.",
        ),
    ],
    delayed: &[
        dethrone::TRIGGER,
        delayed_trigger(delayed::return_carried_under_your_control, "Return that card to the battlefield under your control at the beginning of the next end step."),
    ],
    ..oracle::MARCHESA_THE_BLACK_ROSE
};
