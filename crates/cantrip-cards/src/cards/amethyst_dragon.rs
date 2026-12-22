use cantrip_api::*;
use cantrip_mechanics::{damage_divided, targets};
use cantrip_oracle as oracle;

/// "Explosive Crystal deals 4 damage divided as you choose among any number of targets" (CR 601.2d, 120.3): the targets and each
/// one's share are fixed as the Adventure is cast; a target that has since become illegal is left out with its share (CR 608.2b).
fn explosive_crystal_deals_4_damage_divided(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static EXPLOSIVE_CRYSTAL_CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], explosive_crystal_deals_4_damage_divided),
    divide: Some(Divide { total: 4, reads: None }),
    ..oracle::EXPLOSIVE_CRYSTAL
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&EXPLOSIVE_CRYSTAL_CARD),
    ..oracle::AMETHYST_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&EXPLOSIVE_CRYSTAL_CARD];
