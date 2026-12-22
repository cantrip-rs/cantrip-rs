use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{U}: Put this creature on top of its owner's library." (CR 400.7). Nothing is chosen: the creature itself goes to
/// the top of its owner's library, and leaves the battlefield as it resolves.
fn put_this_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_into_library(&[item.object], LibraryPlace::Top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), put_this_on_top_of_library, "{U}: Put this creature on top of its owner's library.")],
    ..oracle::THALAKOS_MISTFOLK
};
