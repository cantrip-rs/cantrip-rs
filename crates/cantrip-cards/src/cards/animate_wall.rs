use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted Wall can attack as though it didn't have defender." (CR 702.3b, 609.4): the permanent it is attached to, whatever
/// it attacks.
fn enchanted_wall(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    attach::attached_to_it(q, asker, creature)
}

pub static CARD: CardDef = CardDef {
    // "Enchant Wall" (CR 702.5a, 303.4a).
    enchant: Some(targets::WALL),
    attacks_despite_defender: &[enchanted_wall],
    ..oracle::ANIMATE_WALL
};
