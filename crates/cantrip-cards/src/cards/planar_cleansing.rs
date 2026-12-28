use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all nonland permanents." (CR 701.8a): every permanent that is not a land, whoever controls it, destroyed at once; a land that
/// is also another type is a land.
fn destroy_all_nonland_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonland_permanents), ..oracle::PLANAR_CLEANSING };
