use cantrip_api::*;
use cantrip_mechanics::{choose, select, tokens, triggers};
use cantrip_oracle as oracle;

/// The players who can still be chosen: those in the game, less those already chosen.
fn others(g: &dyn Game, chosen: &[Option<PlayerId>]) -> Vec<PlayerId> {
    g.state().apnap().filter(|&player| !chosen.contains(&Some(player))).collect()
}

/// "Choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third
/// player to create two Treasure tokens." (CR 608.2c-d): three different players, each chosen after the one before has done their
/// part, and none at all once there is nobody left to choose. "They put" the counters, not you (CR 122.6). The first may have no creature (the rulings).
fn bestow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, gluntch) = (item.controller, item.object);
    let players = others(g, &[]);
    let first = choose::player(g, you, gluntch, players, "puts two +1/+1 counters on a creature they control", 0)?;
    g.end_sentence();
    if let Some(player) = first {
        let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let rule = select::Selection::of(select::exactly(1), &[]).called("creature");
        for creature in choose::select(g, player, gluntch, Purpose::PutCounters(CounterKind::PlusOne, 2), creatures, rule)? {
            g.add_counters_by(player, creature, CounterKind::PlusOne, 2);
        }
    }
    g.end_sentence();
    let players = others(g, &[first]);
    let second = choose::player(g, you, gluntch, players, "draws a card", 0)?;
    if let Some(player) = second {
        g.draw(player, 1);
    }
    g.end_sentence();
    let players = others(g, &[first, second]);
    if let Some(player) = choose::player(g, you, gluntch, players, "creates two Treasure tokens", 0)? {
        tokens::create(g, player, &tokens::TREASURE, 2)?;
    }
    Ok(())
}

/// Flying is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        bestow,
        "At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third player to create two Treasure tokens.",
    )],
    ..oracle::GLUNTCH_THE_BESTOWER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
