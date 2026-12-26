use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_target_until_leaves_effect, statics, targets, vanishing};
use cantrip_oracle as oracle;

/// The one sentence both parts of the static ability are printed in (CR 613.6).
const HAS_AND_GETS: &str =
    "Idris has all activated and triggered abilities of the exiled card and gets +X/+X, where X is the exiled card's mana value.";

/// "Another artifact you control" (CR 115.1): Idris, made an artifact, is not another one.
fn another_artifact_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::ARTIFACT_YOU_CONTROL.filter)(q, asker, t)
}

/// "Idris has all activated and triggered abilities of the exiled card" (CR 613.1f, layer 6): of each card, where the enters
/// ability exiled more than one (CR 607.3).
fn abilities_of_the_exiled_card(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    for card in view.exiled_with(view.linked_to(source)) {
        statics::grant_activated_and_triggered_abilities_from(view, card, chars);
    }
}

/// "... and gets +X/+X, where X is the exiled card's mana value" (CR 613.4c, layer 7c): the sum of them all, where the enters
/// ability exiled more than one (CR 607.3).
fn plus_its_mana_value(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let exiled = view.exiled_with(view.linked_to(source));
    let x: i32 = exiled.iter().map(|&card| view.mana_value(card, &view.chars(card)) as i32).sum();
    chars.power = chars.power.map(|p| p + x);
    chars.toughness = chars.toughness.map(|t| t + x);
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            THIS_ENTERS,
            exile_target_until_leaves_effect,
            "Imprint \u{2014} When Idris enters, exile another artifact you control until Idris leaves the battlefield.",
        )
        .targets(&[target(another_artifact_you_control)]),
    ],
    statics: &[
        static_ability(Layer::Ability, statics::itself, abilities_of_the_exiled_card, HAS_AND_GETS),
        static_ability(Layer::PtModify, statics::itself, plus_its_mana_value, HAS_AND_GETS).continues(),
    ],
    ..oracle::IDRIS_SOUL_OF_THE_TARDIS
};
