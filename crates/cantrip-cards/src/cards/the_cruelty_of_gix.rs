use cantrip_api::*;
use cantrip_mechanics::{effects, hand, library, targets};
use cantrip_oracle as oracle;

/// "A creature or planeswalker card": the kind Gix's first chapter may take, each card's own.
fn creature_or_planeswalker(q: &dyn Query, card: ObjectId) -> bool {
    let chars = q.chars(card);
    chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
}

/// I: "Target opponent reveals their hand. You choose a creature or planeswalker card from it. That player discards that card."
/// (CR 701.9a, 608.2b): nothing if the opponent is no longer a legal target as the chapter resolves; no choice is asked when the
/// hand holds no creature or planeswalker card (CR 608.2d).
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::discard_chosen_from_revealed_hand_of_kind(g, item, opponent, Purpose::TakeFromHand, "creature or planeswalker", creature_or_planeswalker)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} Target opponent reveals their hand. You choose a creature or planeswalker card from it. That player discards that card.")
            .targets(&[targets::OPPONENT]),
        chapter(2, library::search_for_a_card_to_hand_then_lose_life::<3>, "II \u{2014} Search your library for a card, put that card into your hand, then shuffle. You lose 3 life."),
        chapter(3, effects::return_first_target_to_battlefield, "III \u{2014} Put target creature card from a graveyard onto the battlefield under your control.")
            .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::THE_CRUELTY_OF_GIX
};
