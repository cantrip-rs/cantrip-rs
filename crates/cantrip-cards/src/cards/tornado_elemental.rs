use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature assign its combat damage as though it weren't blocked." (CR 510.1c): this creature itself, all of its
/// damage or none of it, chosen as combat damage is assigned.
fn this_creature(_: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    creature == asker.source
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::damage_each_creature_with_flying(g, item, 6),
        "When this creature enters, it deals 6 damage to each creature with flying.",
    )],
    damage_as_though_unblocked: &[this_creature],
    ..oracle::TORNADO_ELEMENTAL
};
