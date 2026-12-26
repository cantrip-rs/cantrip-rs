use cantrip_api::*;
use cantrip_mechanics::compleated::COMPLEATED;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills three cards. Then if a graveyard has twenty or more cards in it, you draw three cards. Otherwise, you draw a
/// card": any player's graveyard, looked at after the mill (CR 608.2c, the ruling).
fn mill_three_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, 3);
    g.end_sentence();
    let twenty = g.state().seats().any(|p| g.state().graveyard_cards(p).count() >= 20);
    g.draw(item.controller, if twenty { 3 } else { 1 });
    Ok(())
}

fn mill_three_times_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, 3 * u32::from(item.x));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[COMPLEATED],
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets_until_your_next_turn::<-3, 0>, "+1: Until your next turn, up to one target creature gets -3/-0.").targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-2),
            mill_three_then_draw,
            "\u{2212}2: Target player mills three cards. Then if a graveyard has twenty or more cards in it, you draw three cards. Otherwise, you draw a card.",
        )
        .targets(&[targets::PLAYER]),
        ability(loyalty_minus_x(), mill_three_times_x, "\u{2212}X: Target player mills three times X cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::JACE_THE_PERFECTED_MIND
};
