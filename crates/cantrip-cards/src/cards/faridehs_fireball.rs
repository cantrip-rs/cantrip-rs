use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Farideh's Fireball deals 5 damage to target creature or planeswalker. Roll a d20. 1—9 | Farideh's Fireball deals 2 damage to each
/// player. 10—20 | Farideh's Fireball deals 2 damage to each opponent" (CR 706.3, 120.3).
fn faridehs_fireball(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 5);
    match g.roll_die(item.controller, 20).result {
        1..=9 => {
            let hits: Vec<(ObjectId, Target, u32)> = g.state().apnap().map(|p| (item.object, Target::Player(p), 2)).collect();
            g.damage_together(&hits);
        }
        10..=20 => effects::damage_each_opponent(g, item, 2),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], faridehs_fireball),
    ..oracle::FARIDEHS_FIREBALL
};
