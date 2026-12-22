use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A Mountain (CR 205.3i), its word read as this spell's text has it now (CR 612.2).
fn mountain(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Mountain))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>),
    splice: Some(Splice::onto_arcane(sacrifice(2, mountain))),
    ..oracle::TORRENT_OF_STONE
};
