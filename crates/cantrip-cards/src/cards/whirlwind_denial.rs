use cantrip_api::*;
use cantrip_mechanics::{countered_unless_paid, players};
use cantrip_oracle as oracle;

/// "For each spell and ability your opponents control, counter it unless its controller pays {4}." (CR 701.6, 118.12a): no
/// targets, the spells and abilities on the stack as it resolves. Each opponent in turn order from the active player (CR 101.4)
/// says of each of theirs whether to pay {4}, those after knowing it (CR 101.4b); only then are all the unpaid ones countered,
/// at the same time (the ruling). Asking one at a time leaves a player what one choice for all of theirs would: the stack is
/// known, and mana abilities may be activated before the first choice (CR 608.2g).
/// One that can't be countered is still offered, and stays (CR 101.2).
fn deny(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    let mut unpaid = Vec::new();
    players::each_in_turn(g, &opponents, |g, payer| {
        // Top of the stack first: the one that would resolve first.
        let theirs: Vec<(u32, ObjectId, Target)> = g
            .state()
            .stack
            .iter()
            .rev()
            .filter(|i| i.controller == payer)
            .map(|i| {
                let named = if i.kind == StackKind::Spell { Target::Object(i.object) } else { Target::Ability(i.serial) };
                (i.serial, i.object, named)
            })
            .collect();
        for (serial, object, named) in theirs {
            if !g.may_pay_worded(g.item_asker(item, payer), object, of_mana(generic(4)), countered_unless_paid(named))? {
                unpaid.push(serial);
            }
        }
        Ok(())
    })?;
    let countered: Vec<(ObjectId, usize)> = g
        .state()
        .stack
        .iter()
        .enumerate()
        .filter(|(_, i)| unpaid.contains(&i.serial))
        .map(|(at, i)| (i.object, at))
        .collect();
    g.counter_items(&countered);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], deny), ..oracle::WHIRLWIND_DENIAL };
