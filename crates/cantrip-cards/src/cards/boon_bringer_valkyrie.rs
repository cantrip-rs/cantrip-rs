use cantrip_api::*;
use cantrip_mechanics::backup;
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed abilities below it, flying,
/// first strike and lifelink (CR 702.9a, 702.7a, 702.15a), until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink], None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.", backup)],
    ..oracle::BOON_BRINGER_VALKYRIE
};
