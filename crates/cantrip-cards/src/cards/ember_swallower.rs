use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, each player sacrifices three lands of their choice.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{R}{R}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, effects::each_player_sacrifices_lands::<3>, TRIGGER),
    ],
    ..oracle::EMBER_SWALLOWER
};
