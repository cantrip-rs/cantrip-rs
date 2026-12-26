use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Canopy Surge deals 1 damage to each creature with flying and each player. If this spell was kicked, it deals 4 damage to
/// each creature with flying and each player instead." One damage event set, the amount chosen as the spell resolves (CR 608.2c).
fn canopy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if item.kicked > 0 { 4 } else { 1 };
    effects::damage_each_creature_with_flying_and_each_player(g, item, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    spell: spell(&[], canopy),
    ..oracle::CANOPY_SURGE
};
