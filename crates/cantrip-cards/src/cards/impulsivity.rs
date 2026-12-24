use cantrip_api::*;
use cantrip_mechanics::{effects, encore, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_cast_first_target_free_exiling_it,
            "When this creature enters, you may cast target instant or sorcery card from a graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_IN_A_GRAVEYARD]),
        encore::ability(
            mana("{7}{R}{R}"),
            "Encore {7}{R}{R} ({7}{R}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::IMPULSIVITY
};
