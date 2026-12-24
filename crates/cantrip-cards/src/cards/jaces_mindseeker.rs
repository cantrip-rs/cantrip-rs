use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent mills five cards. You may cast an instant or sorcery spell from among them
/// without paying its mana cost." (CR 701.17, 608.2g, 118.9): the five cards are milled from the targeted opponent's
/// library, so they are the opponent's cards; the controller may cast one instant or sorcery among them for nothing, as the
/// trigger resolves, choosing one or declining (CR 608.2d). A card that is not an instant or sorcery is never offered.
fn mill_five_and_may_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let milled = g.mill(opponent, 5);
    g.end_sentence();
    // "An instant or sorcery spell": the spell the card would be cast as is judged (CR 601.3e, `Game::chars_as_cast`).
    choose::cast_up_to_among(
        g,
        item.controller,
        item.object,
        Purpose::CastFree,
        &milled,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, item.controller);
            spell.is(CardType::Instant) || spell.is(CardType::Sorcery)
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        mill_five_and_may_cast_free,
        "When this creature enters, target opponent mills five cards. You may cast an instant or sorcery spell from among them without paying its mana cost.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::JACES_MINDSEEKER
};
