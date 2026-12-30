use cantrip_api::*;
use cantrip_mechanics::{chosen_type::creature_type_other_than_wall_now, effects};
use cantrip_oracle as oracle;

/// "Choose a creature type other than Wall. Each creature becomes that type until end of turn." (CR 608.2d, 205.1a): the
/// creatures on the battlefield as it resolves, whoever controls them, and none that enters later (CR 611.2c). The type replaces
/// every creature type they have.
fn each_creature_becomes_that_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = creature_type_other_than_wall_now(g, item.controller, item.object)?;
    let creatures = effects::creatures_on_the_battlefield(g);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::SetCreatureType(chosen), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_creature_becomes_that_type), ..oracle::STANDARDIZE };
