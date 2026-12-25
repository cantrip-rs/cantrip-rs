use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Psychic Blades — {8}: Creatures you control get +2/+0 and gain menace until end of turn." (CR 611.2c, 702.111)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}"),
        effects::creatures_you_control_get_and_gain::<2, 0, { Keywords::of(&[Keyword::Menace]).0 }>,
        "Psychic Blades \u{2014} {8}: Creatures you control get +2/+0 and gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)",
    )],
    ..oracle::MYRKULS_INVOKER
};
