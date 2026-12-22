use cantrip_api::*;
use cantrip_mechanics::backup;
use cantrip_oracle as oracle;

/// "Backup 1 (CR 702.165a)": the +1/+1 counter, and for another creature this creature's printed ability below it: "This
/// creature can't be blocked by creatures with power 2 or less" (CR 509.1b), until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 1, &[Keyword::CantBeBlockedByPowerTwoOrLess], None)
}

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b), checked as blockers are declared.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[backup::trigger("When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.", backup)],
    ..oracle::CHOMPING_KAVU
};
