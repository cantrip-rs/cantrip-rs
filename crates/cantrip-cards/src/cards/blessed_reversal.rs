use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 3 life for each creature attacking you." (CR 119.3, 508.1b): the attackers aimed at the caster, and not at a
/// planeswalker or another player, counted as the spell resolves (its ruling), so one that has left combat by then does not count
/// (CR 506.4).
fn gain_3_life_for_each_creature_attacking_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = Target::Player(item.controller);
    let attackers = g.state().attackers.iter().filter(|a| a.target == you).count() as i32;
    effects::gain_life(g, item, 3 * attackers)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_3_life_for_each_creature_attacking_you),
    ..oracle::BLESSED_REVERSAL
};
