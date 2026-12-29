use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all tapped creatures. You gain 2 life for each creature destroyed this way." (CR 701.8a, 119.3): the tapped creatures as
/// the spell resolves; the life is 2 for each that really left the battlefield (CR 608.2c).
fn destroy_all_tapped_creatures_and_gain_two_life_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).tapped).collect();
    let destroyed = g.destroy_all(&tapped);
    g.gain_life(item.controller, 2 * destroyed.count() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_tapped_creatures_and_gain_two_life_for_each),
    ..oracle::RIGHTEOUS_FURY
};
