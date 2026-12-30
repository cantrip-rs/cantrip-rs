use cantrip_api::*;
use cantrip_mechanics::{chosen_type, damage_target, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Choose a creature type. Roar of the Crowd deals damage to any target equal to the number of permanents you control of the chosen
/// type" (CR 608.2d, 205.3m, 608.2h): every permanent of the type counts, a creature or not, as the spell resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    let count = permanents_with_subtype_you_control(g, item.controller, chosen) as u32;
    damage_target(g, item, 0, count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::ROAR_OF_THE_CROWD };
