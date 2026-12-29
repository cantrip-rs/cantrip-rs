use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(discard_cards(1)),
        effects::two_plus_one_counters_on_this,
        "{2}{B}, Discard a card: Put two +1/+1 counters on this creature.",
    )],
    ..oracle::MARKOV_DREADKNIGHT
};
