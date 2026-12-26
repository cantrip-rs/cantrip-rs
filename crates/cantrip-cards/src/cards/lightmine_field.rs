use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, combat, triggers};
use cantrip_oracle as oracle;

/// "This enchantment deals damage to each of those creatures equal to the number of attacking creatures": "those creatures" are the
/// ones declared as attackers (`members_of`), dealt the damage if they are still on the battlefield, attacking or not; the number
/// is counted as the ability resolves, a creature put onto the battlefield attacking among them (the rulings).
fn each_of_those_creatures_takes_the_number_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = attacking_creatures(g) as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g.event_objects(item).iter().map(|&id| (item.object, Target::Object(id), n)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKERS_DECLARED, triggers::one_or_more_creatures_attack),
        each_of_those_creatures_takes_the_number_attacking,
        "Whenever one or more creatures attack, this enchantment deals damage to each of those creatures equal to the number of attacking creatures.",
    )
    .members_of(combat::declared_attackers)],
    ..oracle::LIGHTMINE_FIELD
};
