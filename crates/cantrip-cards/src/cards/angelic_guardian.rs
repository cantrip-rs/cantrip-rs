use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "They gain indestructible until end of turn" (CR 611.2c, 702.12): "they" are the creatures that were declared as attackers and
/// set the ability off, those still on the battlefield as it resolves, whoever controls them then.
fn they_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers = g.event_objects(item).to_vec();
    instruction(g, |g| {
        for creature in attackers {
            if g.is_on_battlefield(creature) {
                effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        they_gain_indestructible,
        "Whenever one or more creatures you control attack, they gain indestructible until end of turn.",
    )
    .once_per_batch()],
    ..oracle::ANGELIC_GUARDIAN
};
