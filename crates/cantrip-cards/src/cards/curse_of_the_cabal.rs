use cantrip_api::*;
use cantrip_mechanics::{half_chosen_to_sacrifice, suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player sacrifices half the permanents they control of their choice, rounded down." (CR 701.21a, 107.1a).
fn sacrifice_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let controlled = g.permanents_of(player);
    let chosen = half_chosen_to_sacrifice(g, player, item.object, controlled, false)?;
    g.sacrifice(player, &chosen);
    Ok(())
}

fn any_permanent(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

static SACRIFICE: Question = Question::new("Pay", "sacrifice a permanent to put two time counters on {subject}?", "", "Sacrifice a permanent", "Don't");

/// "That player may sacrifice a permanent of their choice. If the player does, put two time counters on this card." (CR 118.12,
/// 122.1): asked of the player whose upkeep it is.
fn that_player_may_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if g.may_pay(g.item_asker(item, player), item.object, sacrifice(1, any_permanent), &SACRIFICE)? {
        g.end_sentence();
        g.add_counters(item.object, CounterKind::Time, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], sacrifice_half),
    abilities: &[
        suspend::ability(mana("{2}{B}{B}"), "Suspend 2\u{2014}{2}{B}{B}"),
        triggered(
            triggers::EACH_PLAYERS_UPKEEP.functions_in(ZoneKinds::of(&[ZoneKind::Exile])),
            that_player_may_sacrifice,
            "At the beginning of each player's upkeep, if this card is suspended, that player may sacrifice a permanent of their choice. If the player does, put two time counters on this card.",
        )
        .condition(suspend::suspended),
    ],
    suspend: Some(SuspendDef { count: 2, cost: mana("{2}{B}{B}") }),
    ..oracle::CURSE_OF_THE_CABAL
};
