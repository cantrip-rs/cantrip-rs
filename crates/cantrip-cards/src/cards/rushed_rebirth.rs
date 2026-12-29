use cantrip_api::*;
use cantrip_mechanics::{delayed, library, select, targets, triggers};
use cantrip_oracle as oracle;

fn mana_value_below(q: &dyn Query, choice: &Choice, bound: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) < bound)
}

/// "Search your library for a creature card with lesser mana value, put it onto the battlefield tapped, then shuffle."
/// (CR 701.23, 701.24, 202.3, 608.2h): lesser than the mana value of the creature that died, as it last was on the battlefield.
fn find_a_lesser_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(dead) = item.subject.object() else { return Ok(()) };
    let lesser = select::part(&(mana_value_below as SelectFn), g.mana_value(dead), "with lesser mana value");
    library::find_to_battlefield(g, item.controller, item.object, select::CREATURE_CARD.with(lesser), true)?;
    Ok(())
}

/// "Choose target creature. When that creature dies this turn, ..." (CR 603.7a-c): a delayed ability watching it.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], delayed::this_turn_watching_target_0),
    delayed: &[triggered(
        triggers::THIS_DIES,
        find_a_lesser_creature,
        "When that creature dies this turn, search your library for a creature card with lesser mana value, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::RUSHED_REBIRTH
};
