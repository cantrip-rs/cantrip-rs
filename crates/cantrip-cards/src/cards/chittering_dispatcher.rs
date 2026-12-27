use cantrip_api::*;
use cantrip_mechanics::{devoid, myriad, tokens, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

/// Myriad (CR 702.116a) and "When this creature leaves the battlefield" (CR 603.6c, 603.10a). A token copy myriad makes has the
/// second ability too (CR 707.2), so its exile at end of combat makes a Spawn of its own.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        myriad::TRIGGER,
        triggered(
            THIS_LEAVES,
            tokens::create_an_eldrazi_spawn,
            "When this creature leaves the battlefield, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
        ),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::CHITTERING_DISPATCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
