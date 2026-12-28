use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to each other creature." (CR 120.2b): all at once, never to the source.
fn one_damage_to_each_other_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    effects::damage_each_creature_where(g, item, 1, move |_, id| id != source);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, one_damage_to_each_other_creature, "When this creature enters, it deals 1 damage to each other creature.")],
    ..oracle::RAGING_SWORDTOOTH
};
