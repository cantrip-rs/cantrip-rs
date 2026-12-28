use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(
            cost("{R}, {T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
            "{R}, {T}: Target creature gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    // "As this land enters, you may reveal an Elemental card from your hand. If you don't, this land enters tapped." (CR 614.1d)
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Elemental) }, { lands::sub(Subtype::Elemental) }>),
    ..oracle::FLAMEKIN_VILLAGE
};
