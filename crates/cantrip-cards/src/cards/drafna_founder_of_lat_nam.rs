use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Copy target artifact spell you control." (CR 115.1, 707.10): a spell on the stack that is an artifact and is controlled by
/// the ability's controller. A copy of a permanent spell becomes a token (CR 608.3f), which the copy effect already does.
fn artifact_spell_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact) && q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}"), effects::return_first_target_to_hand, "{1}{U}: Return target artifact you control to its owner's hand.")
            .targets(&[targets::ARTIFACT_YOU_CONTROL]),
        // "{3}, {T}: Copy target artifact spell you control. (The copy becomes a token.)" (CR 707.10, 608.3f).
        ability(cost("{3}").and(TAP), copy::copy_target_spell_as_it_is, "{3}, {T}: Copy target artifact spell you control. (The copy becomes a token.)")
            .targets(&[target(artifact_spell_you_control)]),
    ],
    ..oracle::DRAFNA_FOUNDER_OF_LAT_NAM
};
