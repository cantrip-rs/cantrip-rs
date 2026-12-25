use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put two target artifacts on top of their owners' libraries." (CR 115.3, 401.4): the ones still legal targets as the spell
/// resolves go on top together, an owner of both ordering them (CR 608.2b).
fn put_them_on_top_of_their_owners_libraries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = targets::legal_objects(g, item);
    library::put_on_owners_libraries(g, item.object, &artifacts, LibraryPlace::Top)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.between(2, 2)], put_them_on_top_of_their_owners_libraries),
    ..oracle::REBUKING_CEREMONY
};
