use cantrip_api::*;
use cantrip_mechanics::replacements::{artifact_tokens_under_your_control, plus_one};
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

/// "... those tokens plus an additional 1/1 colorless Thopter artifact creature token with flying are created instead"
/// (CR 614.1a): one more for the whole event, whatever kinds of token it creates.
fn plus_a_thopter(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &tokens::THOPTER)]
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Thopter) }>, plus_pt::<1, 1>, "Thopters you control get +1/+1.")],
    replacements: &[plus_tokens(
        artifact_tokens_under_your_control,
        plus_a_thopter,
        "creates those tokens plus an additional 1/1 colorless Thopter artifact creature token with flying instead",
    )],
    ..oracle::STRIDEHANGAR_AUTOMATON
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
