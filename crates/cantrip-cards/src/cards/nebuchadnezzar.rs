use cantrip_api::*;
use cantrip_mechanics::{hand::name_and_discard_random_matches, targets};
use cantrip_oracle as oracle;

/// Name a card, reveal up to X random cards in the opponent's hand, then discard the matching revealed cards (CR 701.9b, 701.20a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    name_and_discard_random_matches(g, item, opponent, item.x as usize)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        effect,
        "{X}, {T}: Choose a card name. Target opponent reveals X cards at random from their hand. Then that player discards all cards with that name revealed this way. Activate only during your turn.",
    )
    .targets(&[targets::OPPONENT])
    .timing(Timing::OwnTurn)],
    ..oracle::NEBUCHADNEZZAR
};
