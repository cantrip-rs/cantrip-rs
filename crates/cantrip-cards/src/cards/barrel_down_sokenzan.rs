use cantrip_api::*;
use cantrip_mechanics::{damage_target, sweep, targets};
use cantrip_oracle as oracle;

/// "Sweep — Return any number of Mountains you control to their owner's hand." (CR 608.2d), then "Barrel Down Sokenzan deals damage
/// to target creature equal to twice the number of Mountains returned this way." (CR 120.3): the number really returned, counted as
/// the spell resolves, doubled; nothing if none came back or if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let returned = sweep::return_any_number_of_lands_you_control(g, item, mountain, "Mountain")?;
    damage_target(g, item, 0, 2 * returned);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BARREL_DOWN_SOKENZAN };
