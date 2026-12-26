use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−2: Chandra deals 4 damage to target creature and 2 damage to that creature's controller." One damage event (CR 120.2). Only the
/// creature is targeted: if it's an illegal target nobody is dealt damage (CR 608.2b).
fn creature_and_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let controller = g.controller(creature);
        g.damage_together(&[(item.object, Target::Object(creature), 4), (item.object, Target::Player(controller), 2)]);
    }
    Ok(())
}

fn ten_to_player_and_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_each_creature_its_player_controls(g, item, 10);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::damage_first_target::<2>, "+1: Chandra deals 2 damage to any target.").targets(&[targets::ANY]),
        ability(loyalty(-2), creature_and_controller, "\u{2212}2: Chandra deals 4 damage to target creature and 2 damage to that creature's controller.").targets(&[targets::CREATURE]),
        ability(loyalty(-8), ten_to_player_and_creatures, "\u{2212}8: Chandra deals 10 damage to target player and each creature that player controls.").targets(&[targets::PLAYER]),
    ],
    ..oracle::CHANDRA_FLAMES_FURY
};
