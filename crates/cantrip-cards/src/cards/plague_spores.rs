use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature and target land. They can't be regenerated" (CR 701.8a, 701.19c): both at once, each that is
/// still a legal target. One land that is also a nonblack creature may be both targets (CR 115.3); it is destroyed as long as it is
/// a legal target for either half (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy_all_no_regen(&targets::legal_objects(g, item));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONBLACK_CREATURE, targets::LAND], effect), ..oracle::PLAGUE_SPORES };
