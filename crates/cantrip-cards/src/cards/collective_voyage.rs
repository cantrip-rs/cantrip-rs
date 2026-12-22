use cantrip_api::*;
use cantrip_mechanics::{join_forces, lands};
use cantrip_oracle as oracle;

/// "Each player searches their library for up to X basic land cards, where X is the total amount of mana paid this way, puts
/// them onto the battlefield tapped, then shuffles": with no mana paid each player still searches and shuffles (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = join_forces::total_mana_paid(g, item)?;
    let searchers: Vec<(PlayerId, u32)> = g.state().apnap().map(|player| (player, paid)).collect();
    lands::each_searches_basic_lands_together(g, &searchers, item.object, true)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::COLLECTIVE_VOYAGE };
