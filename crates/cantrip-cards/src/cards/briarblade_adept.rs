use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::target_creature_gets::<-1, -1>,
            "Whenever this creature attacks, target creature an opponent controls gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        encore::ability(
            mana("{3}{B}"),
            "Encore {3}{B} ({3}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::BRIARBLADE_ADEPT
};
