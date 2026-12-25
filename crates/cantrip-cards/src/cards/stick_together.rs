use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_keeps, select};
use cantrip_oracle as oracle;

/// The four party types, each with the word its question uses.
const PARTY: [(Subtype, &str); 4] =
    [(Subtype::Cleric, "Cleric"), (Subtype::Rogue, "Rogue"), (Subtype::Warrior, "Warrior"), (Subtype::Wizard, "Wizard")];

/// "Chooses a party from among creatures they control" (CR 700.8d): for each of the four types, up to one creature of that type.
/// A creature already chosen is not offered again: choosing it for a second type would keep nothing more.
fn keep_a_party(g: &mut dyn Game, who: PlayerId, source: ObjectId, theirs: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let mut kept: Vec<ObjectId> = Vec::new();
    for (subtype, word) in PARTY {
        let eligible: Vec<ObjectId> = theirs.iter().copied().filter(|&id| !kept.contains(&id) && g.chars(id).has_subtype(subtype)).collect();
        if eligible.is_empty() {
            continue;
        }
        let rule = Selection::listed(select::up_to(1), theirs, eligible).called(word);
        kept.extend(choose::select(g, who, source, Purpose::Keep, theirs.to_vec(), rule)?);
    }
    Ok(kept)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| each_player_keeps(g, |c| c.is(CardType::Creature), |g, who, creatures| keep_a_party(g, who, item.object, creatures))),
    ..oracle::STICK_TOGETHER
};
