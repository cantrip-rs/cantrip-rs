use cantrip_api::*;
use cantrip_mechanics::monstrosity;
use cantrip_oracle as oracle;

const TEXT: &str = "{5}{G}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}{G}{U}"), monstrosity::monstrosity_of_this::<3>, TEXT)],
    ..oracle::FLEETFEATHER_COCKATRICE
};
