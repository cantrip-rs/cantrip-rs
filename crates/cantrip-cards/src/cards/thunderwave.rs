use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Thunderwave deals `n` damage to each creature not chosen this way" (CR 608.2c, 120.2): one damage event for every creature on
/// the battlefield other than the one chosen, all dealt together.
fn damage_each_creature_not_chosen(g: &mut dyn Game, item: &StackItem, chosen: &[ObjectId], n: u32) {
    let hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|c| !chosen.contains(c))
        .map(|c| (item.object, Target::Object(c), n))
        .collect();
    g.damage_together(&hits);
}

/// "Roll a d20." 1—9: 3 damage to each creature. 10—19: you may choose a creature, which takes no damage from it. 20: 6 damage
/// to each creature your opponents control (CR 706.2).
fn roll_for_thunderwave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => {
            effects::damage_each_creature(g, item, 3);
            Ok(())
        }
        10..=19 => {
            let creatures = effects::creatures_on_the_battlefield(g);
            let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, creatures, select::creature_permanents(select::up_to(1)))?;
            damage_each_creature_not_chosen(g, item, &chosen, 3);
            Ok(())
        }
        20 => {
            effects::damage_each_creature_opponents_control(g, item, 6);
            Ok(())
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], roll_for_thunderwave), ..oracle::THUNDERWAVE };
