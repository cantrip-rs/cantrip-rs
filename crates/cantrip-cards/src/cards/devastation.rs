use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all creatures and lands." (CR 701.8a): every permanent that is either or both, whoever controls it, destroyed at once.
fn destroy_all_creatures_and_lands(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_creatures_and_lands), ..oracle::DEVASTATION };
