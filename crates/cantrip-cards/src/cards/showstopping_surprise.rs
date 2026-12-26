use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Choose target creature you control. Turn it face up if it's face down. Then it deals damage equal to its power to each other
/// creature" (CR 708.8, 120.3): its power is read once it has been turned up, or as it is where it can't be (CR 701.40g). The creature
/// is the source of the damage, dealt to every other creature together (CR 120.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.turn_face_up(creature, item.controller);
    g.end_sentence();
    let power = fight::damage_equal_to_power(g, creature);
    let hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id != creature)
        .map(|id| (creature, Target::Object(id), power))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], effect), ..oracle::SHOWSTOPPING_SURPRISE };
