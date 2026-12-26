use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may have this creature assign its combat damage as though it weren't blocked" (CR 510.1c): the creature itself, when it is
/// blocked, and its controller chooses whether to use it as its combat damage is assigned.
fn this_creature(_q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    creature == asker.source
}

pub static CARD: CardDef = CardDef { damage_as_though_unblocked: &[this_creature], ..oracle::SPINEBITER };
