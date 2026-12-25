use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Damage that would be dealt by this creature can't be prevented" (CR 615.12): any damage this creature deals, combat or not,
/// as its source is the creature the ability is on.
fn damage_dealt_by_this_creature(_: &dyn Query, asker: &Asker, source: ObjectId, _: Target, _: bool) -> bool {
    source == asker.source
}

pub static CARD: CardDef = CardDef { unpreventable_damage: &[damage_dealt_by_this_creature], ..oracle::EXCRUCIATOR };
