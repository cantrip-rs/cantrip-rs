use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Channel — {1}{R}, Discard this card: Target creature gets +3/+1 and gains trample until end of turn." (CR 602.1,
/// 611.2a): the channel is an activated ability from the hand, not a spell. Trample and haste are read from the card.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}").and(DISCARD_THIS), effects::target_creature_gets_and_gains_trample::<3, 1>, "Channel \u{2014} {1}{R}, Discard this card: Target creature gets +3/+1 and gains trample until end of turn.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::IRONHOOF_BOAR
};
