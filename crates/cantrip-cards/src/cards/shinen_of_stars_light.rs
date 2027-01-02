use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Channel — {1}{W}, Discard this card: Target creature gains first strike until end of turn." The channel is an
/// activated ability from the hand (CR 602.1), not a spell.
fn gain_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_gain(g, item, Keyword::FirstStrike)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{W}").and(DISCARD_THIS), gain_first_strike, "Channel \u{2014} {1}{W}, Discard this card: Target creature gains first strike until end of turn.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::SHINEN_OF_STARS_LIGHT
};
