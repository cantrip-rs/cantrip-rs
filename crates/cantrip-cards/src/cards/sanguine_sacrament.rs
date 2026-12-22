use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain twice X life" (CR 119.3, 107.3a): one life-gain event of 2X, the value announced as the spell was cast.
/// "Put Sanguine Sacrament on the bottom of its owner's library" (CR 608.2c, 608.2n): the card's instruction, after the life
/// is gained, sends the spell to the bottom of the library instead of the graveyard it would otherwise go to.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 2 * item.x as i32)?;
    g.put_into_library(&[item.object], LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SANGUINE_SACRAMENT };
