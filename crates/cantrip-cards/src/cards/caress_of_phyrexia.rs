use cantrip_api::*;
use cantrip_mechanics::{effects, poison, targets};
use cantrip_oracle as oracle;

/// "Target player draws three cards, loses 3 life, and gets three poison counters." One sentence, one target player, so
/// the poison counters follow the draw and the life loss on the same player.
fn draw_lose_life_and_poison(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws_and_loses_life::<3, 3>(g, item)?;
    poison::target_player_gets::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], draw_lose_life_and_poison),
    ..oracle::CARESS_OF_PHYREXIA
};
