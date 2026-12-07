use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "You draw a card and target opponent may draw a card" (CR 121.2c, 121.3): the target opponent chooses as it resolves, before
/// any card is drawn (not offered when they can't draw a card), as the shared optional draws do (`how_many_to_draw_up_to`); then
/// the two draws are made in turn order from the active player, who is not always the controller (it may enter on an
/// opponent's turn). With the opponent an illegal target nothing happens, the controller's draw included (CR 608.2b, its ruling).
fn draw_and_they_may(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(them) = item.target(0) else { return Ok(()) };
    let they_draw = !g.cant_draw(them, 1) && ask_may(g, them, item.object, Purpose::Ask(&MAY_DRAW))?;
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || p == them).collect();
    for player in players {
        if player == item.controller || they_draw {
            g.draw(player, 1);
        }
    }
    Ok(())
}

/// "Whenever an opponent draws a card, if it isn't that player's turn" (CR 603.4, 121.2): once for each card an opponent of
/// the controller draws while the active player is someone else. A turn cannot change while the ability waits on the
/// stack, so the check as it resolves reads the same.
fn opponent_draws_off_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match triggers::an_opponent_draws_a_card(q, me, event) {
        Some(fired) if matches!(event, Event::Drew { player, .. } if q.state().turn.active != *player) => Some(fired),
        _ => None,
    }
}

const AN_OPPONENT_DRAWS_A_CARD_OFF_TURN: Trigger = when_asked(EventMask::DREW, opponent_draws_off_turn);

/// "Create a tapped Treasure token."
fn tapped_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_treasure(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, draw_and_they_may, "When Tataru Taru enters, you draw a card and target opponent may draw a card.")
            .targets(&[targets::OPPONENT]),
        // "This ability triggers only once each turn" (no numbered rule; CR 603.2h is "do this only once each turn").
        triggered(AN_OPPONENT_DRAWS_A_CARD_OFF_TURN, tapped_treasure, "Scions' Secretary — Whenever an opponent draws a card, if it isn't that player's turn, create a tapped Treasure token. This ability triggers only once each turn.")
            .triggers_each_turn(1),
    ],
    ..oracle::TATARU_TARU
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
