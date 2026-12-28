use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target spell. Create X Treasure tokens, where X is that spell's mana value" (CR 701.6a, 202.3e, 608.2h): the value
/// is read as the spell was on the stack, before it is countered. A spell that is no longer a legal target does nothing at all
/// (CR 608.2b), so there are no Treasures then. A spell with mana value 0 gives none.
fn counter_then_treasures_for_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(spell);
    g.counter(spell);
    if x > 0 {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, x, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_treasures_for_its_mana_value),
    ..oracle::SPELL_SWINDLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
