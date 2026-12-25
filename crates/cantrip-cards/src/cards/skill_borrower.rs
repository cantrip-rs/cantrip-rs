use cantrip_api::*;
use cantrip_mechanics::statics::{grant_activated_abilities_from, itself};
use cantrip_oracle as oracle;

/// "As long as the top card of your library is an artifact or creature card, this creature has all activated abilities of
/// that card" (CR 604.1, 613.1f, layer 6). The top card of its controller's library (CR 401.5) is granted as the Ooze grants
/// from a graveyard: the activated abilities only, as the card has them now (CR 611.3a), with this creature as their source, so an
/// ability that names that card means this creature (its reminder text).
fn top_card_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let s = view.state();
    let controller = s.obj(source).controller;
    let cards: Vec<_> = s
        .zone(Zone::library(controller))
        .first()
        .copied()
        .filter(|&top| {
            let card = view.chars(top);
            card.is(CardType::Artifact) || card.is(CardType::Creature)
        })
        .map(|top| (top, view.chars(top).card))
        .into_iter()
        .collect();
    grant_activated_abilities_from(view, &cards, chars);
}

pub static CARD: CardDef = CardDef {
    // "Play with the top card of your library revealed" (CR 401.5, 701.20a).
    play_rules: &[PlayRule::RevealLibraryTop],
    statics: &[static_ability(
        Layer::Ability,
        itself,
        top_card_abilities,
        "As long as the top card of your library is an artifact or creature card, this creature has all activated abilities of that card.",
    )],
    ..oracle::SKILL_BORROWER
};
