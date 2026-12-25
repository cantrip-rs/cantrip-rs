use cantrip_api::*;
use cantrip_mechanics::{effects, mayhem, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -5/-5 until end of turn." with Mayhem {1}{B} (CR 611.2a, 702.187b): the mayhem way is the cast from the
/// graveyard after a discard this turn, paid at {1}{B}; the -5/-5 is the one effect.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-5, -5>),
    ways: &[mayhem::way(mana("{1}{B}"), "Mayhem {1}{B}")],
    ..oracle::SADISTIC_SLASH
};
