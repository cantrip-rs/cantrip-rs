use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

fn red_white_or_black_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let colors = q.words(asker.source).colors(ColorSet::of(Color::Red).with(Color::White).with(Color::Black));
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).colors.intersects(colors))
}

fn exile_and_copy_as_a_1_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(card).sized(1, 1);
    g.exile(card);
    g.end_sentence();
    copy::create_token_copy_with_haste(g, item, values, Duration::UntilNextTurnOf(item.controller))?;
    Ok(())
}

/// A red, white or black creature card, one of the three being enough (CR 105.2). "Except it's 1/1" is
/// copiable (CR 707.9b, 707.9d); the haste, which lasts until its controller's next turn (CR 611.2a), is not.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        exile_and_copy_as_a_1_1,
        "At the beginning of combat on your turn, exile target red, white, or black creature card from your graveyard. Create a token that's a copy of that card, except it's 1/1. It gains haste until your next turn.",
    )
    .targets(&[target(red_white_or_black_creature_card_in_your_graveyard)])],
    ..oracle::OFFSPRINGS_REVENGE
};
