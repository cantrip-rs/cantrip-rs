use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::destroy_first_target_and_gain_life::<3>,
            "When this creature enters, destroy target creature an opponent controls. You gain 3 life.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        encore::ability(
            mana("{6}{B}{B}"),
            "Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::LAMENTATION
};
