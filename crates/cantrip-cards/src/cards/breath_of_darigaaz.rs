use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Breath of Darigaaz deals 1 damage to each creature without flying and each player. If this spell was kicked, it deals 4
/// damage to each creature without flying and each player instead." (CR 702.33): one damage event set, the amount chosen as the
/// spell resolves from whether its kicker was paid (CR 608.2c).
fn breath(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if item.kicked > 0 { 4 } else { 1 };
    effects::damage_each_creature_without_flying_and_each_player(g, item, n)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    spell: spell(&[], breath),
    ..oracle::BREATH_OF_DARIGAAZ
};
