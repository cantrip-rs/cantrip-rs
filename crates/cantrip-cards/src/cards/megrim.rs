use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This enchantment deals 2 damage to that player" (CR 120.3): the opponent who discarded.
fn two_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER,
        two_damage_to_that_player,
        "Whenever an opponent discards a card, this enchantment deals 2 damage to that player.",
    )],
    ..oracle::MEGRIM
};
