use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When Ghost Council of Orzhova enters, target opponent loses 1 life and you gain 1 life." (CR 119.3)
        triggered(
            THIS_ENTERS,
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "When Ghost Council of Orzhova enters, target opponent loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::creature)),
            delayed::exile_this_then_return_at_next_end_step_0,
            "{1}, Sacrifice a creature: Exile Ghost Council of Orzhova. Return it to the battlefield under its owner's control at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::GHOST_COUNCIL_OF_ORZHOVA
};
