use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cumulative_upkeep, cumulative_upkeep::Payment, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::creature_of_either_color::<{ Color::Red as u8 }, { Color::Green as u8 }>()),
    abilities: &[cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::MIND_HARNESS
};
