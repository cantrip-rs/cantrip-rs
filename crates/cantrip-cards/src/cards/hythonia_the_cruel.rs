use cantrip_api::*;
use cantrip_mechanics::{effects, lands, monstrosity, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{6}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When Hythonia becomes monstrous, destroy all non-Gorgon creatures.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{6}{B}{B}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, effects::destroy_all_creatures_not_of_subtype::<{ lands::sub(Subtype::Gorgon) }>, TRIGGER),
    ],
    ..oracle::HYTHONIA_THE_CRUEL
};
