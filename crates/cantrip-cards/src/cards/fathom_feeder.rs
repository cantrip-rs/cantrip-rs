use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, ingest, library};
use cantrip_oracle as oracle;

/// "{3}{U}{B}: Draw a card. Each opponent exiles the top card of their library." (CR 121.1, 701.13a)
fn draw_then_each_opponent_exiles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    library::each_opponent_exiles_top(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ingest::TRIGGER,
        ability(cost("{3}{U}{B}"), draw_then_each_opponent_exiles, "{3}{U}{B}: Draw a card. Each opponent exiles the top card of their library."),
    ],
    ..oracle::FATHOM_FEEDER
};
