use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw three cards. You may play an additional land this turn." (CR 121.1, 305.2): the three draws come first, then the
/// permission, which lasts until the end of the turn.
fn draw_three_and_play_an_additional_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    g.end_sentence();
    g.additional_land_plays(item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_three_and_play_an_additional_land), ..oracle::URBAN_EVOLUTION };
