use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Untap all Forests" (CR 701.26b): every land with the land type Forest on the battlefield as the ability resolves, whoever controls
/// it, untapped together. "Forest" is read through the words of this card's text, which an effect may have changed (CR 612.1).
fn untap_all_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(forest)).collect();
    g.untap_together(&forests);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), untap_all_forests, "{T}, Sacrifice this creature: Untap all Forests.")],
    ..oracle::LLANOWAR_DRUID
};
