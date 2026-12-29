use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "{T}: Mill two cards." (CR 701.17) and "{2}, Exile this artifact: Shuffle any number of target cards from your graveyard
/// into your library." (CR 115.1c, 115.6, 701.24a, 701.24d): with no target the library is shuffled all the same, and with every
/// chosen target illegal the ability doesn't resolve (CR 608.2b, the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::you_mill::<2>, "{T}: Mill two cards."),
        ability(cost("{2}").and(EXILE_THIS), library::shuffle_chosen_targets_into_your_library, "{2}, Exile this artifact: Shuffle any number of target cards from your graveyard into your library.")
            .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CARD_IN_YOUR_GRAVEYARD }
                .labelled("Cards to shuffle into your library")]),
    ],
    ..oracle::PERPETUAL_TIMEPIECE
};
