use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The owner of target nonland permanent shuffles it into their library, then draws two cards." The owner is taken before
/// the permanent moves, so it is the owner whoever controls the permanent (CR 108.3, 400.3). An illegal target makes the
/// spell do nothing (CR 608.2b).
fn shuffle_then_owner_draws_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    g.end_sentence();
    g.draw(owner, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], shuffle_then_owner_draws_two),
    ..oracle::OBLATION
};
