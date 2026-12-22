use cantrip_api::*;
use cantrip_mechanics::{library, select, tokens};
use cantrip_oracle as oracle;

/// "Search your library for any number of artifact cards, exile them, then create that many 1/1 colorless Myr artifact creature
/// tokens. Then shuffle" (CR 701.23, 701.13, 701.7, 701.24): the tokens are as many as the cards exiled. The search may find no
/// card at all (CR 701.23b), and then no token is created; the library is shuffled either way.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Exile, select::artifact_cards(select::ANY_NUMBER))?;
    let exiled = g.exile_all(&found);
    if !exiled.is_empty() {
        tokens::create(g, you, &tokens::MYR, exiled.len() as u32)?;
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}").and(TAP).and(SACRIFICE_THIS), search, "{6}, {T}, Sacrifice this artifact: Search your library for any number of artifact cards, exile them, then create that many 1/1 colorless Myr artifact creature tokens. Then shuffle.")],
    ..oracle::MYR_INCUBATOR
};
