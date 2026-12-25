use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{2}")),
            "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        ability(Cost::NONE, effects::counter_first_target, "Pay 2 life or {2}: Counter target red or green spell. Any player may activate this ability.")
            .pay_one_of(&[ExtraCost { text: "Pay 2 life", cost: Cost::pay_life(2) }, ExtraCost { text: "Pay {2}", cost: cost("{2}") }])
            .targets(&[targets::spell_of_either_color::<{ Color::Red as u8 }, { Color::Green as u8 }>()])
            .any_player_may_activate(),
    ],
    ..oracle::TIDAL_CONTROL
};
