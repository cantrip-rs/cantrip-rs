use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}, Discard a card at random: Put a +1/+1 counter on target creature." (CR 701.9b, 122.1): the discard is a cost,
    // paid before the target is answered for the counter.
    abilities: &[ability(cost("{1}").and(discard_cards_at_random(1)), effects::plus_one_counter_on_target, "{1}, Discard a card at random: Put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::AMOK
};
