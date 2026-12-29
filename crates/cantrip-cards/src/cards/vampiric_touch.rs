use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Vampiric Touch deals 2 damage to target opponent or planeswalker and you gain 2 life." (CR 120.3, 119.3, 608.2c).
fn two_damage_to_target_opponent_or_planeswalker_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 2, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT_OR_PLANESWALKER], two_damage_to_target_opponent_or_planeswalker_and_gain_two),
    ..oracle::VAMPIRIC_TOUCH
};
