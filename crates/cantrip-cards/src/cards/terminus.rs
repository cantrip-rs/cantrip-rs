use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Put all creatures on the bottom of their owners' libraries." Miracle {W} (CR 702.94a) is the core's. The creatures go at
/// once (CR 401.4); each owner orders their own, in turn order from the active player (CR 101.4), before they are put there
/// together, so each library gets its owner's order (CR 401.4).
fn put_all_creatures_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let owners: Vec<PlayerId> = g.state().apnap().collect();
    let mut order = Vec::new();
    for owner in owners {
        let theirs: Vec<ObjectId> = creatures.iter().copied().filter(|&c| g.obj(c).owner == owner).collect();
        order.extend(library::ask_library_order(g, owner, item.object, &theirs, DestinationKind::LibraryBottom)?);
    }
    g.put_into_library(&order, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], put_all_creatures_on_the_bottom),
    miracle: Some(mana("{W}")),
    ..oracle::TERMINUS
};
