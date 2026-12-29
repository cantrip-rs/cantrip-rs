use cantrip_api::*;
use cantrip_mechanics::{domain, prevention, targets};
use cantrip_oracle as oracle;

/// "{T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of basic land types among
/// lands you control" (CR 615.7, 305.6): X is made as the ability resolves, for its controller.
fn prevent_domain_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    prevention::next_damage_to_target(g, item, 0, 0, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, prevent_domain_damage, "Domain \u{2014} {T}: Prevent the next X damage that would be dealt to target creature this turn, where X is the number of basic land types among lands you control.").targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next X damage that would be dealt to target creature this turn.")],
    ..oracle::SAMITE_PILGRIM
};
