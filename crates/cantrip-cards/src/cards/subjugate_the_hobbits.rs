use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each noncommander creature with mana value 3 or less" (CR 202.3, 903.3): every creature on the battlefield, whoever
/// controls it, that is not a commander and whose mana value is 3 or less (a test at 3, not 4). The set is taken once,
/// on resolution, then changes hands at once with no end (CR 611.2a, 611.2c, 613.1b).
fn gain_control_of_each_small_noncommander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| !g.obj(id).commander && g.mana_value(id) <= 3)
        .collect();
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_control_of_each_small_noncommander),
    ..oracle::SUBJUGATE_THE_HOBBITS
};
