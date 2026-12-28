use cantrip_api::*;
use cantrip_mechanics::{behold, effects, lands};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn." (CR 602.2b, 701.21a, 611.2c): any Goblin you
/// control pays, this one included; every Goblin creature on the battlefield as the ability resolves gets it, whoever
/// controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(1, behold::goblin)),
        effects::all_creatures_of_subtype_get_and_gain_until_end_of_turn::<{ lands::sub(Subtype::Goblin) }, 2, 0, 0>,
        "{T}, Sacrifice a Goblin: Goblin creatures get +2/+0 until end of turn.",
    )],
    ..oracle::GOBLIN_LOOKOUT
};
