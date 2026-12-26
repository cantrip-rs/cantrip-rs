use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, targets, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Whenever you cast or copy an instant or sorcery spell" is magecraft's event without its ability word: once for the spell cast and
/// once for each copy.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            MAGECRAFT,
            effects::damage_first_target::<1>,
            "Whenever you cast or copy an instant or sorcery spell, Ral deals 1 damage to target opponent or planeswalker.",
        )
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
        ability(loyalty(2), |g, item| effects::scry(g, item, 1), "+2: Scry 1."),
        ability(
            loyalty(-2),
            delayed::watch_for_the_next::<0>,
            "−2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
        ),
    ],
    delayed: &[copy::COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST],
    ..oracle::RAL_STORM_CONDUIT
};
