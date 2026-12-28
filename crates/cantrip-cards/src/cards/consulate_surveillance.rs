use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, you get {E}{E}{E}{E} (four energy counters)." (CR 603.6a, 107.14).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::you_get_energy::<4>,
            "When this enchantment enters, you get {E}{E}{E}{E} (four energy counters).",
        ),
        ability(
            Cost::pay_energy(2),
            prevention::all_damage_to_you_from_chosen_source_this_turn,
            "Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice.",
        ),
    ],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE
        .text("Prevent all damage that would be dealt to you this turn by a source of your choice.")],
    ..oracle::CONSULATE_SURVEILLANCE
};
