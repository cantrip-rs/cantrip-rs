use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Shuffle Serene Remembrance and up to three target cards from a single graveyard into their owners' libraries" (CR 701.24a,
/// 608.2b): the cards still legal, and the spell itself, go into their owners' libraries, which are shuffled. With no target the
/// spell still shuffles itself in; with all its chosen targets gone it does not resolve at all.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut shuffling = targets::legal_objects(g, item);
    shuffling.push(item.object);
    g.put_into_library(&shuffling, LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD.between(0, 3).together(targets::IN_A_SINGLE_GRAVEYARD)], effect),
    ..oracle::SERENE_REMEMBRANCE
};
