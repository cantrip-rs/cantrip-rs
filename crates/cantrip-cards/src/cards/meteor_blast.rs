use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Meteor Blast deals 4 damage to each of X targets." X targets are chosen as the spell is cast (CR 601.2c, 115.1a); each target
/// still legal as the spell resolves is dealt 4 (CR 608.2b). Illegal targets are not affected.
fn meteor_blast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.counted()], meteor_blast),
    ..oracle::METEOR_BLAST
};
