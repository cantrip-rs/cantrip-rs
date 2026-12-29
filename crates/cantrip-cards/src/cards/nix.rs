use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell if no mana was spent to cast it." (CR 601.2h): the mana spent on the spell is read as it resolves; a spell
/// cast for no mana at all, like Black Lotus, is countered, and one with any mana spent on it resolves.
fn counter_if_no_mana_was_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if g.history().mana_spent_to_cast(spell).next().is_none() {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_if_no_mana_was_spent), ..oracle::NIX };
