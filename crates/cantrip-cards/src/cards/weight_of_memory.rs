use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw three cards. Target player mills three cards." (CR 608.2c, 121.1, 701.17a): the controller draws first, so one who targets
/// themself mills the three cards below those drawn.
fn draw_three_then_target_player_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 3)?;
    g.end_sentence();
    effects::target_player_mills::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], draw_three_then_target_player_mills_three),
    ..oracle::WEIGHT_OF_MEMORY
};
