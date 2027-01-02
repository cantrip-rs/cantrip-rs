use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put this creature and each creature it's blocking on top of their owners' libraries, then those players shuffle." (CR 509.1g,
/// 701.24a): blocking nothing, it goes alone and only its owner shuffles (the ruling). If it has left, the creatures are those it was
/// blocking as it left (CR 608.2h), and "those players" are the owners of all of these still, whichever can be put there.
fn go_home(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut going = vec![item.object];
    going.extend(g.creatures_blocked_by(item.object));
    let owners: Vec<PlayerId> = g.state().apnap().filter(|&p| going.iter().any(|&id| g.obj(id).owner == p)).collect();
    going.retain(|&id| targets::permanent(g, id));
    g.put_into_library(&going, LibraryPlace::Top);
    g.end_sentence();
    for owner in owners {
        g.shuffle(owner);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        go_home,
        "{T}: Put this creature and each creature it's blocking on top of their owners' libraries, then those players shuffle.",
    )],
    ..oracle::GOMAZOA
};
