use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

const BROTHERHOOD: u8 = 0;
const ENCLAVE: u8 = 1;

/// "As this enchantment enters, choose Brotherhood or Enclave" (CR 614.12a, 607.2f). One with no choice made (a permanent that
/// became a copy of it) has neither ability (the ruling).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Brotherhood — At the beginning of your upkeep" (CR 503.1), only while Brotherhood was chosen.
fn brotherhood_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(BROTHERHOOD)).then(|| triggers::your_upkeep(q, me, event)).flatten()
}

/// "Each opponent draws a card. You draw a card for each card drawn this way." (CR 121.1, 121.2c, 614.6): opponents draw in turn
/// order from the active player; then as many cards as were drawn - a draw replaced by something else drew none, one drawn in an
/// opponent's place by another player counts.
fn opponents_draw_then_you_draw_as_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let since = g.history().head() as usize;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    for opponent in opponents {
        g.draw(opponent, 1);
    }
    g.end_sentence();
    let drawn = g.history().all()[since..].iter().filter(|r| matches!(r.event, Event::Drew { .. })).count() as u32;
    g.draw(you, drawn);
    Ok(())
}

/// "• Enclave — Whenever a player attacks you with one or more creatures" (CR 508.3d), only while Enclave was chosen: the
/// shared "a player attacks you" matcher, carrying how many creatures were declared attacking you (the ruling: removal and
/// creatures put onto the battlefield attacking change nothing).
fn enclave_attacked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if choose::chosen_option(q, me, &CARD) != Some(ENCLAVE) {
        return None;
    }
    let mut fired = triggers::an_opponent_attacks_you(q, me, event)?;
    fired.data[0] = q.state().attackers.iter().filter(|a| a.target == Target::Player(me.controller)).count() as u32;
    Some(fired)
}

/// "That player gets twice that many rad counters" (CR 122.1i).
fn that_player_gets_twice_as_many_rad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(attacker) = item.subject else { return Ok(()) };
    g.give_rad(attacker, item.data[0] * 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Brotherhood", "Enclave"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, brotherhood_upkeep),
            opponents_draw_then_you_draw_as_many,
            "Brotherhood \u{2014} At the beginning of your upkeep, each opponent draws a card. You draw a card for each card drawn this way.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, enclave_attacked),
            that_player_gets_twice_as_many_rad,
            "Enclave \u{2014} Whenever a player attacks you with one or more creatures, that player gets twice that many rad counters.",
        ),
    ],
    ..oracle::STRUGGLE_FOR_PROJECT_PURITY
};
