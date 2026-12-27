use cantrip_api::*;
use cantrip_mechanics::effects::damage_each_opponent_and_each_creature_and_planeswalker_they_control;
use cantrip_oracle as oracle;

/// "End the Festivities deals 1 damage to each opponent and each creature and planeswalker they control." (CR 120.2): all at once.
fn one_to_each_opponent_creature_and_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_opponent_and_each_creature_and_planeswalker_they_control(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], one_to_each_opponent_creature_and_planeswalker), ..oracle::END_THE_FESTIVITIES };
