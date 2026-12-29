use cantrip_api::*;
use cantrip_mechanics::copy::create_token_copy_of_target;
use cantrip_mechanics::replacements::{plus_one, tokens_you_would_create};
use cantrip_mechanics::targets;
use cantrip_mechanics::tokens::MAP;
use cantrip_oracle as oracle;

/// "If you would create one or more artifact tokens" (CR 614.1a): what they would be as created, a copy exception that makes one an
/// artifact included (CR 707.9b).
fn artifact_tokens_you_would_create(q: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    tokens_you_would_create(q, me, proposal)
        && matches!(proposal, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).is(CardType::Artifact))
}

/// "... instead create those tokens plus an additional Map token" (CR 614.1a): one Map more in the same event, however many
/// kinds of artifact token it makes (`replacements::plus_one`). The Map is created as they are, so what the effect says of them
/// says it of the Map too. It is the Map token Worldwalker Helm's text names now (CR 612.4, 612.2a).
fn plus_a_map(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &MAP)]
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}, {T}"),
        create_token_copy_of_target,
        "{1}{U}, {T}: Create a token that's a copy of target artifact token you control.",
    )
    .targets(&[targets::ARTIFACT_TOKEN_YOU_CONTROL])],
    replacements: &[plus_tokens(
        artifact_tokens_you_would_create,
        plus_a_map,
        "creates those tokens plus an additional Map token instead",
    )],
    ..oracle::WORLDWALKER_HELM
};

pub static EXTRA: &[&CardDef] = &[&MAP];
