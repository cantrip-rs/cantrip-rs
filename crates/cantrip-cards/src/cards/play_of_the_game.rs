use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all nonland permanents" (CR 608.2, 701.13a): every nonland permanent on the battlefield, the caster's own included, is
/// exiled as the spell resolves; lands stay.
fn exile_all_nonland_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let objects: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.exile_all(&objects);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_all_nonland_permanents), ..oracle::PLAY_OF_THE_GAME };
