use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, damage_target, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Hobbit's Sting deals X damage to target creature, where X is the number of creatures you control plus the number of Foods you
/// control." (CR 120.3, 608.2h): counted as it resolves; a Food creature is one of each (the ruling), and any Food permanent is a
/// Food, a token or not.
fn sting(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creatures_you_control(g, item.controller) + permanents_with_subtype_you_control(g, item.controller, Subtype::Food);
    damage_target(g, item, 0, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], sting), ..oracle::HOBBITS_STING };
