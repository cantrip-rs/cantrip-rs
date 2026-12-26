use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Burn the Impure deals 3 damage to target creature. If that creature has infect, Burn the Impure deals 3 damage to that
/// creature's controller." (CR 120.3); whether the creature has infect is read as the spell resolves, before the damage (CR 608.2h).
fn damage_creature_then_its_controller_if_infect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = targets::object(g, item, 0);
    let infect = creature.is_some_and(|id| g.chars(id).has(Keyword::Infect));
    let controller = creature.map(|id| g.controller(id));
    effects::damage_first_target::<3>(g, item)?;
    if let (true, Some(controller)) = (infect, controller) {
        g.damage(item.object, Target::Player(controller), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_creature_then_its_controller_if_infect),
    ..oracle::BURN_THE_IMPURE
};
