use cantrip_api::*;
use cantrip_mechanics::{damage_divided, targets};
use cantrip_oracle as oracle;

/// "Violent Eruption deals 4 damage divided as you choose among any number of targets" (CR 601.2d, 608.2c): each target still
/// legal takes its share. The announcement gives each target at least 1 (the core's `Divide`), not asked again here.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, 4)], damage),
    divide: Some(Divide { total: 4, reads: None }),
    madness: Some(mana("{1}{R}{R}")),
    ..oracle::VIOLENT_ERUPTION
};
