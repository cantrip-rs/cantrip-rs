use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Channel — {X}{U}, Discard this card: X target creatures gain flying until end of turn." (CR 107.3, 601.2b-c, 702.9b):
/// X is announced as the cost is paid and the X targets are chosen after it. Each target still legal as this resolves gains
/// flying until end of turn (CR 608.2b); with X = 0 no target is asked for.
fn each_target_gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_gain(g, item, Keyword::Flying)
}

/// "{2}{U}: Another target creature gains flying until end of turn." (CR 702.9b, 611.2a): the target may not be this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}"), effects::first_target_gains_flying, "{2}{U}: Another target creature gains flying until end of turn.")
            .targets(&[targets::OTHER_CREATURE]),
        ability(cost("{X}{U}").and(DISCARD_THIS), each_target_gains_flying, "Channel \u{2014} {X}{U}, Discard this card: X target creatures gain flying until end of turn.")
            .targets(&[targets::CREATURE.counted()])
            .targets_after_x()
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_DRIFTER
};
