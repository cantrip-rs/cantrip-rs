use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Channel: "{R}, Discard this card: Target creature gains haste until end of turn." (CR 602.2, 118.3, 611.2a): activated from
/// hand, so the card is discarded as the cost; haste lasts until the end of the turn.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(DISCARD_THIS),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
        "Channel \u{2014} {R}, Discard this card: Target creature gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])
    .from(ZoneKind::Hand)],
    ..oracle::SHINEN_OF_FURYS_FIRE
};
