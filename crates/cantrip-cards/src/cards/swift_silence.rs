use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Counter all other spells. Draw a card for each spell countered this way." (CR 701.6a, 608.2c): one instruction counters them all at
/// once, whoever controls them, so they reach their owners' graveyards together and a "one or more" ability triggers once
/// (CR 603.2c). A spell that can't be countered stays and is not counted (CR 101.2). Abilities are not spells.
fn counter_all_other_spells_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<(ObjectId, usize)> = g
        .state()
        .stack
        .iter()
        .enumerate()
        .filter(|(_, i)| i.kind == StackKind::Spell && i.object != item.object)
        .map(|(at, i)| (i.object, at))
        .collect();
    let countered = g.counter_items(&others);
    g.end_sentence();
    g.draw(item.controller, countered);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], counter_all_other_spells_then_draw), ..oracle::SWIFT_SILENCE };
