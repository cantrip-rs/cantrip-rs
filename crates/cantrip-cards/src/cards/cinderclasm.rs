use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Cinderclasm deals 1 damage to each creature. If it was kicked, it deals 2 damage to each creature instead." One damage
/// event for the amount chosen as the spell resolves (CR 608.2c, 702.33a); no player is dealt damage.
fn cinderclasm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if item.kicked > 0 { 2 } else { 1 };
    effects::damage_each_creature(g, item, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    spell: spell(&[], cinderclasm),
    ..oracle::CINDERCLASM
};
