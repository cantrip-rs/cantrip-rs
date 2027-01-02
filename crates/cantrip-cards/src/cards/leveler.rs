use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Exile all cards from your library." (CR 406.2): every card at once, face up. A player loses only once they then try to
/// draw (CR 704.5b, the ruling).
fn exile_your_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().zone(Zone::library(item.controller)).to_vec();
    g.exile_all(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, exile_your_library, "When this creature enters, exile all cards from your library.")],
    ..oracle::LEVELER
};
