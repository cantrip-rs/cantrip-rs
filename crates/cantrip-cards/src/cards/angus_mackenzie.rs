use cantrip_api::*;
use cantrip_mechanics::{combat, prevention};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}{W}{U}").and(TAP), prevention::all_combat_damage_listed_first_this_turn,
        "{G}{W}{U}, {T}: Prevent all combat damage that would be dealt this turn. Activate only before the combat damage step.")
        .condition(combat::only_before_combat_damage_step)],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::ANGUS_MACKENZIE
};
