use cantrip_api::*;
use cantrip_mechanics::creatures_you_control;
use cantrip_oracle as oracle;

/// "Each opponent loses 1 life for each creature you control." (CR 119.3, 608.2h): your creatures are counted once, as the
/// spell resolves, and every opponent loses that much.
fn fate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control(g, item.controller);
    g.each_opponent_loses_life(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], fate), ..oracle::GRUESOME_FATE };
