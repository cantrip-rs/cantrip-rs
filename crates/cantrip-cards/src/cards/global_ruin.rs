use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_keeps, select};
use cantrip_oracle as oracle;

/// The five basic land types, each with the word its question uses.
const BASIC_LAND_TYPES: [(Subtype, &str); 5] =
    [(Subtype::Plains, "Plains"), (Subtype::Island, "Island"), (Subtype::Swamp, "Swamp"), (Subtype::Mountain, "Mountain"), (Subtype::Forest, "Forest")];

/// "Chooses from the lands they control a land of each basic land type": one is asked for each type, from the lands of that
/// type. A land with two basic land types may be chosen for either or both (the ruling), so it is offered for each. The only
/// land of a type is kept without asking.
fn keep_a_land_of_each_basic_type(g: &mut dyn Game, who: PlayerId, source: ObjectId, theirs: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let mut kept: Vec<ObjectId> = Vec::new();
    for (land_type, word) in BASIC_LAND_TYPES {
        let eligible: Vec<ObjectId> = theirs.iter().copied().filter(|&id| g.chars(id).has_subtype(land_type)).collect();
        if eligible.len() <= 1 {
            kept.extend(eligible);
            continue;
        }
        let rule = Selection::listed(select::exactly(1), theirs, eligible).called(word);
        kept.extend(choose::select(g, who, source, Purpose::Keep, theirs.to_vec(), rule)?);
    }
    Ok(kept)
}

pub static CARD: CardDef = CardDef {
    // A land with no basic land type can't be chosen, so it is sacrificed (the ruling).
    spell: spell(&[], |g, item| each_player_keeps(g, |c| c.is(CardType::Land), |g, who, lands| keep_a_land_of_each_basic_type(g, who, item.object, lands))),
    ..oracle::GLOBAL_RUIN
};
