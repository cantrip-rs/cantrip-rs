use cantrip_api::*;
use cantrip_mechanics::{effects, players, targets};
use cantrip_oracle as oracle;

const DRAW_A_CARD: Question =
    Question::new("Draw", "draw a card?", "For each card drawn this way, Explosion of Riches deals 5 damage to a random opponent of its controller", "Draw", "Don't draw");

/// "Draw a card, then each other player may draw a card. Whenever a card is drawn this way, Explosion of Riches deals 5 damage to target
/// opponent chosen at random from among your opponents" (CR 121.1, 101.4, 121.2c, 603.12): you draw, the other players choose in turn
/// order and then draw in that order, and one ability triggers "for each card drawn while it was resolving" (the ruling), its target
/// chosen as it is put on the stack. The cards are counted in what was drawn: one more that a replacement effect has a player draw is
/// drawn this way, whoever draws it, and a draw replaced by something else drew no card (CR 614.6).
fn each_draws_and_an_opponent_burns_for_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    g.draw(item.controller, 1);
    g.end_sentence();
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut drawing: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &others, |g, player| {
        if effects::ask_may_draw(g, player, item.object, 1, &DRAW_A_CARD)? {
            drawing.push(player);
        }
        Ok(())
    })?;
    for player in drawing {
        g.draw(player, 1);
    }
    let drawn = g.history().all()[before..].iter().filter(|r| matches!(r.event, Event::Drew { .. })).count();
    for _ in 0..drawn {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_draws_and_an_opponent_burns_for_it),
    delayed: &[delayed_trigger(
        effects::damage_first_target::<5>,
        "Whenever a card is drawn this way, Explosion of Riches deals 5 damage to target opponent chosen at random from among your opponents.",
    )
    .targets(&[targets::OPPONENT.chosen_at_random()])],
    ..oracle::EXPLOSION_OF_RICHES
};
