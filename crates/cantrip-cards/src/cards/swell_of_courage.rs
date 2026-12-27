use cantrip_api::*;
use cantrip_mechanics::{effects, reinforce};
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+2 until end of turn" (CR 611.2a): an instant with no target.
/// "Reinforce X—{X}{W}{W}" (CR 702.77a): from hand, with X announced when it is activated, X +1/+1 counters go on the target
/// creature (`reinforce::x_ability`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 2>),
    abilities: &[reinforce::x_ability(
        mana("{X}{W}{W}"),
        "Reinforce X\u{2014}{X}{W}{W} ({X}{W}{W}, Discard this card: Put X +1/+1 counters on target creature.)",
    )],
    ..oracle::SWELL_OF_COURAGE
};
