use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, tokens};
use cantrip_oracle as oracle;

/// "Whenever an opponent draws their first card each turn, if it's not their turn" (CR 121.2, 603.2, 603.4): the turn is the
/// drawing player's opponent's, so an opponent's own draw step never counts.
fn an_opponent_draws_their_first_card_off_their_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. }
            if *player != me.controller && q.state().turn.active != *player && history::drawn_this_turn(q, *player) == 0 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Whenever one or more Devils you control attack one or more players" (CR 508.1, 603.2c): once for a declaration with any of
/// your Devils attacking a player; `data[0]` is the set of players so attacked, a bit by seat. A planeswalker attacked counts for
/// no player (ruling).
fn devils_you_control_attack_players(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    let devil = lands::word(q, me.source, lands::sub(Subtype::Devil));
    let mut attacked = 0u32;
    for attacker in q.state().attackers.iter() {
        if let Target::Player(defender) = attacker.target
            && q.controller(attacker.id) == me.controller
            && q.chars(attacker.id).has_subtype(devil)
        {
            attacked |= 1 << defender.0;
        }
    }
    (attacked != 0).then_some(Fired { subject: Target::None, data: [attacked, 0] })
}

/// "You and those players each draw a card, then discard a card at random" (CR 101.4, 121.2c, 701.9b).
fn draw_and_discard_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacked = item.data[0];
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || attacked & (1 << p.0) != 0).collect();
    effects::each_of_draws_then_discards_at_random(g, &players, 1, 1);
    Ok(())
}

fn create_a_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DEVIL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DREW, an_opponent_draws_their_first_card_off_their_turn),
            create_a_devil,
            "Whenever an opponent draws their first card each turn, if it's not their turn, you create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\"",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, devils_you_control_attack_players),
            draw_and_discard_at_random,
            "Whenever one or more Devils you control attack one or more players, you and those players each draw a card, then discard a card at random.",
        ),
    ],
    ..oracle::ZURZOTH_CHAOS_RIDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
