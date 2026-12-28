use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn." (CR 603.2, 105.2c): the spell's colorlessness is
/// read on the stack. The ability works only on the battlefield (CR 113.6), so casting this colorless creature does not pump it.
/// Devoid is colorless (CR 702.114a); flying is a core keyword of the card's JSON, with no code here.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast),
        effects::this_gets::<1, 0>,
        "Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.",
    )],
    ..oracle::SKY_SCOURER
};
