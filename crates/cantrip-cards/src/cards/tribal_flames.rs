use cantrip_api::*;
use cantrip_mechanics::{damage_target, domain, targets};
use cantrip_oracle as oracle;

/// "Tribal Flames deals X damage to any target, where X is the number of basic land types among lands you control" (CR 608.2h, 305.6):
/// the count is made as it resolves, for its controller.
fn deal_domain_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    damage_target(g, item, 0, n);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], deal_domain_damage), ..oracle::TRIBAL_FLAMES };
