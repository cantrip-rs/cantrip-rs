use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{5}, {T}").and(EXILE_THIS), library::shuffle_first_target_in, "{5}, {T}, Exile this land: Target creature's owner shuffles it into their library.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::OMINOUS_CEMETERY
};
