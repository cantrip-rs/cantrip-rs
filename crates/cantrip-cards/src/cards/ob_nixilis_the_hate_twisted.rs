use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "−2: Destroy target creature. Its controller draws two cards." (CR 608.2h): whoever controls it as this resolves draws, whether
/// or not it was destroyed (the rulings); with an illegal target nobody does.
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    destroy_target(g, item, 0);
    g.end_sentence();
    g.draw(controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_DRAWS_A_CARD,
            |g, item| effects::damage_that_player(g, item, 1),
            "Whenever an opponent draws a card, Ob Nixilis deals 1 damage to that player.",
        ),
        ability(loyalty(-2), minus_two, "\u{2212}2: Destroy target creature. Its controller draws two cards.").targets(&[targets::CREATURE]),
    ],
    ..oracle::OB_NIXILIS_THE_HATE_TWISTED
};
