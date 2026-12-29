use cantrip_api::*;
use cantrip_mechanics::{adapt, cost_reduction};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each instant and sorcery card in your graveyard" (CR 601.2f, 602.2b): generic mana
/// only, so it never costs less than {U} (CR 118.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{7}{U}"), adapt::adapt_this::<4>, "{7}{U}: Adapt 4.").cost_change(|q, asker, costed, targets| {
        cost_reduction::for_each_instant_and_sorcery_in_your_graveyard(q, asker.source, asker.controller, costed, targets)
    })],
    ..oracle::PTERAMANDER
};
