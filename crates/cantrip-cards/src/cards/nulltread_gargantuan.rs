use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put a creature you control on top of its owner's library" (CR 608.2d, 400.3): the controller chooses
/// a creature they control as the ability resolves, which may be this creature itself. Nothing is put if there is none.
fn put_a_creature_you_control_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOnLibrary, creatures, select::creature_permanents(select::as_many_as_can(1)))?;
    g.put_into_library(&chosen, LibraryPlace::Top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, put_a_creature_you_control_on_top, "When this creature enters, put a creature you control on top of its owner's library.")],
    ..oracle::NULLTREAD_GARGANTUAN
};
