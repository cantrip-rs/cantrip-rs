use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Wall creatures can attack as though they didn't have defender." (CR 702.3b, 609.4): every player's, "Wall" read through
/// this card's words (CR 612.2).
fn wall_creature(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    let chars = q.chars(creature);
    chars.is(CardType::Creature) && chars.has_subtype(q.words(asker.source).subtype(Subtype::Wall))
}

pub static CARD: CardDef = CardDef { attacks_despite_defender: &[wall_creature], ..oracle::ROLLING_STONES };
