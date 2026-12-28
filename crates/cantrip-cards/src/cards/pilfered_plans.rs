use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills two cards. Draw two cards." (CR 608.2c, 701.17a, 121.1): in that order, so a controller who targets themself
/// mills the top two and draws the two below them (the ruling).
fn target_player_mills_two_then_you_draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_mills::<2>(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_mills_two_then_you_draw_two),
    ..oracle::PILFERED_PLANS
};
