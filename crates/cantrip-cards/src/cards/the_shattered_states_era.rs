use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            effects::gain_control_untap_haste_until_end_of_turn,
            "I \u{2014} Gain control of target creature until end of turn. Untap it. It gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        chapter(2, effects::creatures_you_control_get::<1, 0>, "II \u{2014} Creatures you control get +1/+0 until end of turn."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    ..oracle::THE_SHATTERED_STATES_ERA
};
