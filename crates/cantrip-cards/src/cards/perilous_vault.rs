use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all nonland permanents." (CR 608.2c, 701.13a): every nonland permanent as the ability resolves, whoever controls it,
/// in one move.
fn exile_all_nonland_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let nonlands: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.exile_all(&nonlands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP).and(EXILE_THIS), exile_all_nonland_permanents, "{5}, {T}, Exile this artifact: Exile all nonland permanents.")],
    ..oracle::PERILOUS_VAULT
};
