use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}{W}{W}: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn." (CR 611.2c, 702.7, 702.15)
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}{W}{W}"),
            effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::FirstStrike, Keyword::Lifelink]).0 }>,
            "{4}{W}{W}: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.",
        ),
        ability(
            cost("{4}{W}{W}").and(EXILE_THIS),
            effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::FirstStrike, Keyword::Lifelink]).0 }>,
            "{4}{W}{W}, Exile this card from your graveyard: Creatures you control get +2/+2 and gain first strike and lifelink until end of turn.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SOUL_OF_THEROS
};
