use cantrip_api::*;
use cantrip_mechanics::{prevention, spore};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        ability(
            remove_counters(CounterKind::Spore, 3),
            prevention::all_combat_damage_listed_first_this_turn,
            "Remove three spore counters from this creature: Prevent all combat damage that would be dealt this turn.",
        ),
    ],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::SPORE_FLOWER
};
