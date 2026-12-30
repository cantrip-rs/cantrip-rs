use cantrip_api::*;
use cantrip_mechanics::{damage_target, domain, targets};
use cantrip_oracle as oracle;

/// "Artillery Blast deals X damage to target tapped creature, where X is 1 plus the number of basic land types among lands you control"
/// (CR 608.2h, 305.6): the count is made as it resolves, for its controller.
fn deal_one_plus_domain_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32 + 1;
    damage_target(g, item, 0, n);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::TAPPED_CREATURE], deal_one_plus_domain_damage), ..oracle::ARTILLERY_BLAST };
