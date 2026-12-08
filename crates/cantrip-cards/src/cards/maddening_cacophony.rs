use cantrip_api::*;
use cantrip_mechanics::half_of_library_rounded_up;
use cantrip_oracle as oracle;

/// "Each opponent mills eight cards. If this spell was kicked, instead each opponent mills half their library, rounded up."
/// One effect, so a kicked spell mills half only, never eight as well (CR 608.2c). Every opponent of the spell's controller mills
/// together, as one instruction (CR 701.17a, 101.4), each amount counted from that opponent's own library as the spell
/// resolves, before any card moves. "Kicked" is the spell's own (CR 702.33a): a copy of a kicked spell is kicked too
/// (CR 707.10), and its controller is the one whose opponents mill.
fn mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mills: Vec<(PlayerId, u32)> = g
        .state()
        .opponents(item.controller)
        .map(|opponent| (opponent, if item.kicked > 0 { half_of_library_rounded_up(g, opponent) } else { 8 }))
        .collect();
    g.mill_together(&mills);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{U}")),
    spell: spell(&[], mill),
    ..oracle::MADDENING_CACOPHONY
};
