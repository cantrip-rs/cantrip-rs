use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, prevention};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn. You gain 1 life for each attacking creature" (CR 615.1, 119.3): the attacking
/// creatures, whoever controls them, are counted as the spell resolves.
fn prevent_combat_and_gain_life_per_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_listed_first_this_turn(g, item)?;
    let life = attacking_creatures(g) as i32;
    g.gain_life(item.controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_combat_and_gain_life_per_attacker),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::RESPITE
};
