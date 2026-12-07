use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Creatures you control gain indestructible until end of turn." The creatures are those the
/// controller has as the ability resolves, the Spirit already sacrificed as its cost (CR 602.1a, 601.2h, 611.2c); a creature that
/// enters later does not gain it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Sacrifice this creature: Creatures you control gain indestructible until end of turn.",
    )],
    ..oracle::SELFLESS_SPIRIT
};
