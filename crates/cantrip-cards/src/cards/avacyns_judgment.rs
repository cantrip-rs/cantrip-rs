use cantrip_api::*;
use cantrip_mechanics::{damage_divided, madness, targets};
use cantrip_oracle as oracle;

/// "2 damage", or "if this spell's madness cost was paid, X damage ... instead" (CR 601.2d, 702.35a): the total divided as the
/// spell is cast, X the one announced for the madness cost.
fn total(q: &dyn Query, asker: &Asker, x: u32) -> u32 {
    if madness::paid(q, asker.source) { x } else { 2 }
}

/// Each target still legal takes the share announced for it (CR 608.2b, 608.2d).
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], damage),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(total) }),
    madness: Some(mana("{X}{R}")),
    ..oracle::AVACYNS_JUDGMENT
};
