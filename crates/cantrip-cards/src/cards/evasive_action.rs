use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays, domain, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1} for each basic land type among lands you control" (CR 118.12, 305.6): the
/// count is made as it resolves, for the controller of this spell. The cost is that much generic mana, with no {X} in it.
fn counter_unless_pays_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    counter_unless_pays(g, item, 0, generic(n))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_unless_pays_domain), ..oracle::EVASIVE_ACTION };
