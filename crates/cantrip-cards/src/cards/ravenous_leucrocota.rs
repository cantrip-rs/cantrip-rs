use cantrip_api::*;
use cantrip_mechanics::monstrosity;
use cantrip_oracle as oracle;

const TEXT: &str = "{6}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}{G}"), monstrosity::monstrosity_of_this::<3>, TEXT)],
    ..oracle::RAVENOUS_LEUCROCOTA
};
