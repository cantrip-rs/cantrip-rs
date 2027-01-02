use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Excavation Explosion deals 3 damage to any target. Create a tapped Powerstone token." The damage is dealt first, then the
/// Powerstone is created (CR 120.3, CR 608.2c, CR 111.10h).
fn damage_three_then_tapped_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    g.end_sentence();
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], damage_three_then_tapped_powerstone),
    ..oracle::EXCAVATION_EXPLOSION
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
