use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Taste of Blood deals 1 damage to target player or planeswalker and you gain 1 life." (CR 120.3, 119.3, 608.2c).
fn one_damage_to_target_player_or_planeswalker_and_gain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 1, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], one_damage_to_target_player_or_planeswalker_and_gain_one),
    ..oracle::TASTE_OF_BLOOD
};
