use cantrip_api::*;
use cantrip_mechanics::{radiance, targets};
use cantrip_oracle as oracle;

/// "Brightflame deals X damage to target creature and each other creature that shares a color with it. You gain life equal to the
/// damage dealt this way." (CR 119.3): the damage all of them were dealt, whatever their toughness; damage that was
/// prevented was not dealt (CR 615.6).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dealt = radiance::deals_damage(g, item, item.x);
    g.gain_life(item.controller, dealt as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BRIGHTFLAME };
