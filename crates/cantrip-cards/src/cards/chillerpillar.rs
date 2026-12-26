use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "{4}{S}{S}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it becomes monstrous. {S} can be paid with one mana from a snow source.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{S}{S}"), monstrosity::monstrosity_of_this::<2>, TEXT)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_flying,
        "As long as this creature is monstrous, it has flying.",
    )],
    ..oracle::CHILLERPILLAR
};
