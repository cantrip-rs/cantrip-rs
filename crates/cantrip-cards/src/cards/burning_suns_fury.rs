use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+0 and gain haste until end of turn." (CR 611.2a, 611.2c, 608.2b): one instruction for
/// every target still legal on resolution, each getting the pump and haste. Invasion of Kylem prints the same shape with vigilance too.
fn pump_and_gain_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 2, 0);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], pump_and_gain_haste),
    ..oracle::BURNING_SUNS_FURY
};
