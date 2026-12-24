use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "If that opponent has more life than another of your opponents" (CR 603.4), about `attacked`, an opponent of `you`.
fn has_more_life_than_another_opponent(q: &dyn Query, you: PlayerId, attacked: PlayerId) -> bool {
    let life = q.state().player(attacked).life;
    q.state().opponents(you).any(|other| other != attacked && q.state().player(other).life < life)
}

/// "Whenever a player attacks one of your opponents, if that opponent has more life than another of your opponents" (CR 508.3e,
/// 603.4): once for each opponent attacked, however many creatures attack them - the declaration's first creature
/// attacking that player is the event - and never for an attack on a planeswalker or a battle. The ability is about the
/// attacking player and keeps the player attacked as its data, so neither changes with what becomes of the creature.
fn a_player_attacks_an_opponent_with_more_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender: Target::Player(attacked), .. } = event else { return None };
    let first = q.state().attackers.iter().find(|a| a.target == Target::Player(*attacked))?;
    let yours = q.state().opponents(me.controller).any(|opponent| opponent == *attacked);
    if first.id != *attacker || !yours || !has_more_life_than_another_opponent(q, me.controller, *attacked) {
        return None;
    }
    Some(Fired { subject: Target::Player(q.controller(*attacker)), data: [u32::from(attacked.0), 0] })
}

/// "That attacking player draws a card and you put two +1/+1 counters on a creature you control" (CR 608.2c, 608.2d): the
/// creature is chosen as the ability resolves, from none if you control none (the rulings). The "if" is asked again first, with
/// each player's life as it is now (CR 603.4).
fn attacking_player_draws_and_you_add_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, attacked) = (item.controller, PlayerId(item.data[0] as u8));
    let Some(attacking) = item.subject.player() else { return Ok(()) };
    if !has_more_life_than_another_opponent(g, you, attacked) {
        return Ok(());
    }
    g.draw(attacking, 1);
    let permanents = g.permanents_of(you);
    for creature in choose::select(g, you, item.object, Purpose::Choose, permanents, select::creature_permanents(select::exactly(1)))? {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_player_attacks_an_opponent_with_more_life),
        attacking_player_draws_and_you_add_counters,
        "Whenever a player attacks one of your opponents, if that opponent has more life than another of your opponents, that attacking player draws a card and you put two +1/+1 counters on a creature you control.",
    )],
    ..oracle::BREENA_THE_DEMAGOGUE
};
