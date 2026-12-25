use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent reveals their hand. You may cast an instant or sorcery spell from among those cards
/// without paying its mana cost." (CR 701.20a, 608.2g, 118.9, 601.3e): the hand is revealed to every player, then the controller may
/// cast one instant or sorcery among those cards, judged as the spell it would be, for {0}. Nothing is cast when the hand is empty,
/// and nothing happens if the opponent is no longer a legal target (CR 608.2b).
fn reveal_and_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    if hand.is_empty() {
        return Ok(());
    }
    g.reveal(opponent, &hand);
    let you = item.controller;
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &hand,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, you);
            spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_and_cast_free,
        "When this creature enters, target opponent reveals their hand. You may cast an instant or sorcery spell from among those cards without paying its mana cost.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::MINDCLAW_SHAMAN
};
