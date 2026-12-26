use cantrip_api::*;
use cantrip_mechanics::{lands, prevention};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, lands::snow_mountain),
        prevention::all_combat_damage_listed_first_this_turn,
        "Sacrifice a snow Mountain: Prevent all combat damage that would be dealt this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::GLACIAL_CREVASSES
};
