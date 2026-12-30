use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature on the battlefield. Prevent all combat damage that would be dealt this turn" (CR 119.3, 615.1): the
/// creatures are counted as the spell resolves, before the prevention is made.
fn gain_life_per_creature_then_prevent_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = g.state().battlefield().iter().filter(|&&id| g.chars(id).is(CardType::Creature)).count() as i32;
    g.gain_life(item.controller, creatures);
    prevention::all_combat_damage_listed_first_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_life_per_creature_then_prevent_combat),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::BLUNT_THE_ASSAULT
};
