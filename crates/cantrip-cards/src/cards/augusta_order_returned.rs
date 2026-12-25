use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Each player exiles a card from their graveyard" (CR 701.13a, 101.4): in turn order from the active player, each player
/// still in the game chooses a card from their own graveyard as this resolves (nothing if it is empty); then all the chosen
/// cards are exiled together. A reflexive ability follows if one or more nonland cards were exiled, counting those
/// that really were (CR 603.12, 614.6). The 2026-03-20 rulings: the target is chosen when the reflexive ability goes on the stack.
fn each_player_exiles_a_card_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let graveyard = g.state().graveyard_cards(player).collect();
        chosen.extend(choose::select(g, player, item.object, Purpose::Exile, graveyard, select::cards(select::exactly(1)))?);
        Ok(())
    })?;
    let exiled = g.exile_all(&chosen);
    let nonland = exiled.iter().filter(|&&card| g.obj(card).zone.is(ZoneKind::Exile) && !g.chars(card).is(CardType::Land)).count();
    if nonland > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, nonland as u32);
    }
    Ok(())
}

/// "When one or more nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature" (CR 122.1,
/// 608.2c): as many counters as the cards exiled, on the target still an attacking creature as this resolves (CR 608.2b).
fn that_many_counters_on_target_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        each_player_exiles_a_card_from_their_graveyard,
        "Whenever Augusta attacks, each player exiles a card from their graveyard. When one or more nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature.",
    )],
    delayed: &[delayed_trigger(
        that_many_counters_on_target_attacker,
        "When one or more nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::AUGUSTA_ORDER_RETURNED
};
