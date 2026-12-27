use cantrip_api::*;
use cantrip_mechanics::{copy, targets, tokens};
use cantrip_oracle as oracle;

/// "Target non-Saga token you control" (CR 115.1, 205.3h): the subtype is read through this card's words (CR 612.2).
fn non_saga_token_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::TOKEN_YOU_CONTROL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saga)))
}

const COPY_A_TOKEN: &str = "II, III, IV, V, VI \u{2014} Create a token that's a copy of target non-Saga token you control.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_a_treasure, "I \u{2014} Create a Treasure token."),
        chapter(2, copy::create_token_copy_of_target, COPY_A_TOKEN).targets(&[target(non_saga_token_you_control)]),
        chapter(3, copy::create_token_copy_of_target, COPY_A_TOKEN).targets(&[target(non_saga_token_you_control)]),
        chapter(4, copy::create_token_copy_of_target, COPY_A_TOKEN).targets(&[target(non_saga_token_you_control)]),
        chapter(5, copy::create_token_copy_of_target, COPY_A_TOKEN).targets(&[target(non_saga_token_you_control)]),
        chapter(6, copy::create_token_copy_of_target, COPY_A_TOKEN).targets(&[target(non_saga_token_you_control)]),
    ],
    ..oracle::CITY_OF_DEATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
