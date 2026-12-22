use cantrip_api::*;
use cantrip_mechanics::backup;
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed ability below it, deathtouch
/// (CR 702.2b), until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::Deathtouch], None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup)],
    ..oracle::SERPENT_BLADE_ASSAILANT
};
