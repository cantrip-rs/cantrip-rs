use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "This creature can't block." (CR 604.1).
pub static BACK: CardDef = CardDef { keywords: Keywords::of(&[Keyword::CantBlock]), ..oracle::UNHALLOWED_CATHAR };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        delayed::at_next_end_step_about_what_it_became::<0>,
        "When this creature dies, return it to the battlefield transformed under your control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(
        delayed::return_carried_transformed::<false>,
        "Return it to the battlefield transformed under your control at the beginning of the next end step.",
    )],
    back: Some(&BACK),
    ..oracle::LOYAL_CATHAR
};
