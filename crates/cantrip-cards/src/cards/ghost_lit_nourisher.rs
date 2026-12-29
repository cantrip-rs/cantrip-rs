use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{G}, {T}: Target creature gets +2/+2 until end of turn." (CR 602.1, 611.2a): the tap ability is an activated
/// ability of the battlefield creature. "Channel — {3}{G}, Discard this card: Target creature gets +4/+4 until end of
/// turn." (CR 602.1): the channel is an activated ability from the hand, not a spell.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}").and(TAP), effects::target_creature_gets::<2, 2>, "{2}{G}, {T}: Target creature gets +2/+2 until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(cost("{3}{G}").and(DISCARD_THIS), effects::target_creature_gets::<4, 4>, "Channel \u{2014} {3}{G}, Discard this card: Target creature gets +4/+4 until end of turn.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_NOURISHER
};
