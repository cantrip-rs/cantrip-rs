use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(remove_counters(CounterKind::Healing, 1), prevention::next_1_damage_to_this_this_turn,
            "Remove a healing counter from this creature: Prevent the next 1 damage that would be dealt to this creature this turn."),
        ability(cost("{2}{W}"), effects::counters_on_self::<{ CounterKind::Healing as usize }, 1>, "{2}{W}: Put a healing counter on this creature."),
    ],
    // This creature enters with four healing counters (CR 614.1c, 122.6).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Healing as usize }, 4>),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to this creature this turn.")],
    ..oracle::URSINE_FYLGJA
};
