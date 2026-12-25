use cantrip_api::*;
use cantrip_mechanics::{attractions, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

/// "Prize — Create two Treasure tokens, then sacrifice Pick-a-Beeble and open an Attraction." (CR 702.159b) One that is no longer
/// its controller's cannot be sacrificed (CR 701.21a), and the Attraction is opened all the same.
fn two_treasures_then_sacrifice_this_and_open_an_attraction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false)?;
    g.sacrifice(item.controller, &[item.object]);
    attractions::open_an_attraction(g, item)
}

/// "Visit — Roll a six-sided die. Put a number of luck counters on Pick-a-Beeble equal to the result and create a Treasure token.
/// Then if there are six or more luck counters on Pick-a-Beeble, claim the prize!" The counters are looked at once, as the
/// ability resolves; one that has left the battlefield has none.
fn roll_for_luck(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let roll = g.roll_die(item.controller, 6);
    g.end_sentence();
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::Luck, roll.result);
    }
    tokens::create_a_treasure(g, item)?;
    g.end_sentence();
    if g.is_on_battlefield(item.object) && g.obj(item.object).counters(CounterKind::Luck) >= 6 {
        attractions::claim_the_prize(g, item, two_treasures_then_sacrifice_this_and_open_an_attraction)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        roll_for_luck,
        "Visit — Roll a six-sided die. Put a number of luck counters on Pick-a-Beeble equal to the result and create a Treasure token. Then if there are six or more luck counters on Pick-a-Beeble, claim the prize!",
    )],
    ..oracle::PICK_A_BEEBLE
};
