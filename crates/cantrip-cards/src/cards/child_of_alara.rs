use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "When Child of Alara dies, destroy all nonland permanents. They can't be regenerated" (CR 701.8a, 701.19c, 603.10a): every nonland
/// permanent on the battlefield as the trigger resolves, whoever controls it; no regeneration shield is used (CR 701.19c), and an
/// indestructible permanent stays.
fn destroy_all_nonland_permanents_no_regen(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        destroy_all_nonland_permanents_no_regen,
        "When Child of Alara dies, destroy all nonland permanents. They can't be regenerated.",
    )],
    ..oracle::CHILD_OF_ALARA
};
