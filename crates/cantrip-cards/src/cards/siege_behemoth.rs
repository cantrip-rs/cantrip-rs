use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as this creature is attacking, for each creature you control, you may have that creature assign its combat damage as
/// though it weren't blocked." (CR 510.1c): each creature its controller controls, this one among them, chosen creature by creature
/// as combat damage is assigned. Whether this creature is itself blocked doesn't matter.
fn creatures_you_control_while_this_attacks(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.is_attacking(asker.source) && statics::creature_you_control(q, asker, creature)
}

pub static CARD: CardDef =
    CardDef { damage_as_though_unblocked: &[creatures_you_control_while_this_attacks], ..oracle::SIEGE_BEHEMOTH };
