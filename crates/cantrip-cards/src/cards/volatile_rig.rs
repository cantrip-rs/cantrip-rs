use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::triggers::{THIS_DEALT_DAMAGE, THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, flip a coin. If you lose the flip, it deals 4 damage to each creature and each player." (CR 705.1,
/// 120.3). The creature is in the graveyard by now, so it is not among the creatures damaged; it is the damage's source all the same.
fn flip_or_damage_everything(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        effects::damage_each_creature_and_player_n(g, item, 4);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    abilities: &[
        triggered(THIS_DEALT_DAMAGE, effects::flip_or_sacrifice_this, "Whenever this creature is dealt damage, flip a coin. If you lose the flip, sacrifice this creature."),
        triggered(THIS_DIES, flip_or_damage_everything, "When this creature dies, flip a coin. If you lose the flip, it deals 4 damage to each creature and each player."),
    ],
    ..oracle::VOLATILE_RIG
};
