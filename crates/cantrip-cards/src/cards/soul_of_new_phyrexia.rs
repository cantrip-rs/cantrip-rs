use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{5}"),
            effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
            "{5}: Permanents you control gain indestructible until end of turn.",
        ),
        // It functions only in its owner's graveyard, and its cost exiles it (CR 113.6m).
        ability(
            cost("{5}").and(EXILE_THIS),
            effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
            "{5}, Exile this card from your graveyard: Permanents you control gain indestructible until end of turn.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SOUL_OF_NEW_PHYREXIA
};
