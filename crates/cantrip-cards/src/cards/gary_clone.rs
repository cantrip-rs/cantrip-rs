use cantrip_api::*;
use cantrip_mechanics::{library, pump, triggers};
use cantrip_oracle as oracle;

/// "Each creature you control named Gary Clone gets +1/+0 until end of turn" (CR 201.2a, 611.2c): the creatures its controller controls
/// with that name as the trigger resolves, all in one instruction.
fn each_gary_clone_you_control_gets_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let name = g.card_id(&CARD);
    let named: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && library::object_has_name(g, id, name))
        .collect();
    g.one_instruction(&mut |g| {
        for &creature in &named {
            pump(g, item.object, creature, 1, 0);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{2}")),
    abilities: &[
        triggers::SQUAD,
        triggered(
            triggers::THIS_ATTACKS,
            each_gary_clone_you_control_gets_plus_one,
            "Whenever this creature attacks, each creature you control named Gary Clone gets +1/+0 until end of turn.",
        ),
    ],
    ..oracle::GARY_CLONE
};
