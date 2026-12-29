use cantrip_api::*;
use cantrip_mechanics::{support, targets};
use cantrip_oracle as oracle;

/// "Support 2." (CR 701.41a): a +1/+1 counter on each of up to two target creatures, whoever controls them.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], support::support),
    ..oracle::LEAD_BY_EXAMPLE
};
