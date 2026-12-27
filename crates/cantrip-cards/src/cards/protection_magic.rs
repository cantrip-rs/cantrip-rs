use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a shield counter on each of up to three target creatures." (CR 122.1c, 608.2b): each target still legal gets one, all
/// at once.
fn shield_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::Shield, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], shield_each_target),
    ..oracle::PROTECTION_MAGIC
};
