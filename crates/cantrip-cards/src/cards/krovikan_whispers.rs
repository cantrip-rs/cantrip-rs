use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cumulative_upkeep, cumulative_upkeep::Payment, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{U/B}")),
            "Cumulative upkeep {U} or {B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            triggers::THIS_DIES,
            effects::lose_life_for_each_counter_on_this::<{ CounterKind::Age as usize }, 2>,
            "When this Aura is put into a graveyard from the battlefield, you lose 2 life for each age counter on it.",
        ),
    ],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::KROVIKAN_WHISPERS
};
