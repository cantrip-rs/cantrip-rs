use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all other spells and counter all abilities." (CR 701.13, 701.6a, 113.3b-c, 608.2c): one instruction. Every other spell on the
/// stack goes to its owner's exile at once, one that can't be countered too, since exiling is not countering; every activated and
/// triggered ability on the stack is countered.
fn exile_spells_and_counter_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let stack = &g.state().stack;
    let spells: Vec<ObjectId> = stack.iter().filter(|i| i.kind == StackKind::Spell && i.object != item.object).map(|i| i.object).collect();
    let abilities: Vec<(ObjectId, usize)> = stack.iter().enumerate().filter(|(_, i)| i.kind != StackKind::Spell).map(|(at, i)| (i.object, at)).collect();
    instruction(g, |g| {
        g.counter_items(&abilities);
        g.exile_all(&spells);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_spells_and_counter_abilities), ..oracle::SUMMARY_DISMISSAL };
