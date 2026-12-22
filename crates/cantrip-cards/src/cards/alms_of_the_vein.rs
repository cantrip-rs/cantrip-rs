use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 3 life and you gain 3 life" (CR 119.3): the opponent loses first, then the controller gains,
/// and the gain happens whether or not the opponent could lose the life.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life_you_gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    madness: Some(mana("{B}")),
    ..oracle::ALMS_OF_THE_VEIN
};
