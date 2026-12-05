use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Defender is a core keyword (content JSON). "{T}: Creatures you control gain haste until end of turn." - the creatures
/// its controller controls as the ability resolves, this one included, and none that enters later (CR 611.2c); the {T}
/// cost waits out summoning sickness (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>, "{T}: Creatures you control gain haste until end of turn.")],
    ..oracle::CRASHING_DRAWBRIDGE
};
