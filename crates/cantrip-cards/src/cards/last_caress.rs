use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player loses 1 life and you gain 1 life. Draw a card." (CR 119.3, 121.1): the loss and the gain come first, then the
/// draw. With its one target illegal the spell does not resolve, so there is no draw either (CR 608.2b).
fn drain_1_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_n_life_you_gain_n::<1>(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], drain_1_then_draw),
    ..oracle::LAST_CARESS
};
