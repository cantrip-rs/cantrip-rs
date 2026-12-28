use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all nonbasic lands." (CR 701.8a, 608.2c): every land on the battlefield without the basic supertype (CR 205.4a),
/// whatever its land types and whoever controls it, destroyed at once.
fn destroy_all_nonbasic_lands(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let nonbasic = |id: ObjectId| g.chars(id).is(CardType::Land) && !g.chars(id).supertypes.basic;
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| nonbasic(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonbasic_lands), ..oracle::RUINATION };
