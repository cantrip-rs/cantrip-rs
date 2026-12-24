use cantrip_api::*;
use cantrip_mechanics::{attach, combat, pump, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature attacks, each other creature that's attacking one of your opponents gets +1/+1 until end of turn"
/// (CR 508.1m, 611.2c): other than the creature that attacked (the trigger's subject), whoever controls it, read as the trigger resolves.
fn others_attacking_your_opponents_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let state = g.state();
    let others: Vec<ObjectId> = state
        .attackers
        .iter()
        .map(|a| a.id)
        .filter(|&id| Target::Object(id) != item.subject && combat::attacking_one_of_your_opponents(state, item.controller, id))
        .collect();
    instruction(g, |g| {
        for creature in others {
            pump(g, item.object, creature, 1, 1);
        }
    });
    Ok(())
}

/// "Enchanted creature gets +1/+1 and is goaded" (CR 701.15): the goader is this Aura's controller (CR 701.15b), read through
/// `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::attached_creature_attacks_subject),
        others_attacking_your_opponents_get_plus_one,
        "Whenever enchanted creature attacks, each other creature that's attacking one of your opponents gets +1/+1 until end of turn.",
    )],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    goads: &[attach::attached_to_it],
    ..oracle::MARTIAL_IMPETUS
};
