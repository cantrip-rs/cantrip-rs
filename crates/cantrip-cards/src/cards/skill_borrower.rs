use cantrip_api::*;
use cantrip_mechanics::statics::{has_activated_abilities_of_revealed_library_top, itself};
use cantrip_oracle as oracle;

/// "As long as the top card of your library is an artifact or creature card, this creature has all activated abilities of
/// that card" (CR 604.1, 613.1f, layer 6).
fn top_card_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    has_activated_abilities_of_revealed_library_top(view, source, chars, |card| card.is(CardType::Artifact) || card.is(CardType::Creature));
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
