use cantrip_api::*;
use cantrip_mechanics::{targets, damage_divided};
use cantrip_oracle as oracle;

/// "Boulderfall deals 5 damage divided as you choose among any number of targets." (CR 608.2).
fn boulderfall_deals_5_damage_divided(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ANY.between(0, TargetSpec::ANY_NUMBER)],
        boulderfall_deals_5_damage_divided,
    ),
    divide: Some(Divide { total: 5, reads: None }),
    ..oracle::BOULDERFALL
};
