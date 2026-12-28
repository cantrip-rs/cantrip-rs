use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, targets};
use cantrip_oracle as oracle;

/// "Choose a nonlegendary creature on the battlefield. Target creature becomes a copy of that creature until end of turn" (CR
/// 608.2d, 707.2): the choice is made as the spell resolves and targets nothing, so hexproof is no matter, and the target itself
/// may be chosen, which changes nothing.
fn target_becomes_a_copy_of_the_chosen_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).supertypes.legendary).collect();
    let rule = select::creature_permanents(select::exactly(1));
    let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::CopyWhich, creatures, rule)?.first() else { return Ok(()) };
    let values = g.copiable_values(chosen);
    copy::become_copies(g, item.object, &[target], values, values, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], target_becomes_a_copy_of_the_chosen_creature), ..oracle::CYTOSHAPE };
