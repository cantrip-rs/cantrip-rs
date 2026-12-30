use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. If {B} was spent to cast this spell, that spell's controller mills X cards, where X is the spell's
/// mana value." (CR 701.6, 601.2h, 701.17a, 608.2b): the spell's controller and mana value are read before it is countered; the
/// black mana is read from this spell's own payment. A target that is no longer legal does nothing at all.
fn counter_then_its_controller_mills_its_mana_value_if_black_was_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let black_spent = g.obj(item.object).spent.get(Mana::B) > 0;
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    let mana_value = g.mana_value(spell);
    g.counter(spell);
    g.end_sentence();
    if black_spent {
        g.mill(its_controller, mana_value);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_its_controller_mills_its_mana_value_if_black_was_spent),
    ..oracle::INDUCE_PARANOIA
};
