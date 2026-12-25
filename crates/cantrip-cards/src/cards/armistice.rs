use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You draw a card and target opponent gains 3 life" (CR 121.1, 119.3), one instruction after the other.
fn draw_and_target_opponent_gains_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    effects::target_player_gains_life(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W}{W}"),
        draw_and_target_opponent_gains_three,
        "{3}{W}{W}: You draw a card and target opponent gains 3 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ARMISTICE
};
