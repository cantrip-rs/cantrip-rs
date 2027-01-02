use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature can't block." (CR 509.1a) is the keyword, read from the card. The channel, "Target creature can't
/// block this turn" (CR 602.1, 611.2a), is an activated ability from the hand, not a spell.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[
        ability(cost("{1}{B}").and(DISCARD_THIS), effects::first_target_cant_block_this_turn, "Channel \u{2014} {1}{B}, Discard this card: Target creature can't block this turn.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::SHINEN_OF_FEARS_CHILL
};
