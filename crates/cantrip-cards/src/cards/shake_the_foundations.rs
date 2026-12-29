use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Shake the Foundations deals 1 damage to each creature without flying." (CR 120.3), then "Draw a card." (CR 121.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_without_flying::<1>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SHAKE_THE_FOUNDATIONS };
