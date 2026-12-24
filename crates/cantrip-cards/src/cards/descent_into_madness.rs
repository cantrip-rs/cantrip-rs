use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, triggers};
use cantrip_oracle as oracle;

/// "Put a despair counter on this enchantment, then each player exiles X permanents they control and/or cards from their hand, where X
/// is the number of despair counters on this enchantment": the counter goes on first, so X is read after it (CR 608.2c). Each player in
/// turn order chooses up to X of the permanents and cards in hand they control (CR 101.4); then every choice is exiled at once.
fn each_player_exiles_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Despair, 1);
    let x = g.state().obj(item.object).counters(CounterKind::Despair) as u32;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut exiled: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players, |g, who| {
        let mut options: Vec<ObjectId> = g.permanents_of(who);
        options.extend(g.hand_of(who).iter().copied());
        let chosen = choose::select(g, who, item.object, Purpose::Exile, options, select::cards(select::as_many_as_can(x)))?;
        exiled.extend(chosen);
        Ok(())
    })?;
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_player_exiles_x,
        "At the beginning of your upkeep, put a despair counter on this enchantment, then each player exiles X permanents they control and/or cards from their hand, where X is the number of despair counters on this enchantment.",
    )],
    ..oracle::DESCENT_INTO_MADNESS
};
