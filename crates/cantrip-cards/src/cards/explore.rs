use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may play an additional land this turn. Draw a card." Two sentences of one resolution, in the order written
/// (CR 608.2c): the permission (CR 305.2), which lasts until end of turn and adds to any other effect that does the
/// same (the ruling), then the draw (CR 121.1), whether or not a land is played. Cast on another player's turn it still
/// draws, and the permission lets its controller play no land on a turn that is not theirs (CR 305.1).
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.additional_land_plays(item, 1);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::EXPLORE };
