use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. You get an amount of {E} equal to its mana value." (CR 701.6, 107.14, 202.3, 608.2h): the mana value is
/// read as the spell is countered, so it is the spell's own. Nothing is countered and no energy is got if the spell is gone
/// (CR 608.2b).
fn counter_and_get_energy_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(spell) as i32;
    g.counter(spell);
    g.change_energy(item.controller, mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_get_energy_equal_to_its_mana_value),
    ..oracle::ELECTROSIPHON
};
