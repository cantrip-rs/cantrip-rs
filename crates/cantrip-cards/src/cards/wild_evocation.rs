use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, triggers};
use cantrip_oracle as oracle;

/// "That player reveals a card at random from their hand. If it's a land card, the player puts it onto the battlefield.
/// Otherwise, the player casts it without paying its mana cost if able." (CR 701.20a, 608.2g, 118.9): the cast is required and so
/// not theirs to give up (`CastTerms::if_able`); a card that can't be cast stays in the hand (the rulings). Which face of several
/// is a choice of the cast, so one that can't be completed leaves the others to be tried.
fn evocation(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(player, &shown);
    g.end_sentence();
    if g.chars(card).is(CardType::Land) {
        g.put_onto_battlefield_by(card, player, false, player)?;
        return Ok(());
    }
    g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), caster: Some(player), if_able: true, ..CastTerms::default() })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        evocation,
        "At the beginning of each player's upkeep, that player reveals a card at random from their hand. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able.",
    )],
    ..oracle::WILD_EVOCATION
};
