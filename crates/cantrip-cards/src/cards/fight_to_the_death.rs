use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all blocking creatures and all blocked creatures." (CR 701.8, 509.1h, 509.1a): every creature that is blocking, and every
/// attacking creature that is blocked (it stays blocked after its blockers leave, CR 509.1h), is destroyed at once.
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_blocking(id) || g.is_blocked(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FIGHT_TO_THE_DEATH
};
