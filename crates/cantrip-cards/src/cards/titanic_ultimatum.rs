use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Until end of turn, creatures you control get +5/+5 and gain first strike, trample, and lifelink." (CR 611.2c): the
/// creatures you control as this resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[],
        effects::creatures_you_control_get_and_gain::<5, 5, { Keywords::of(&[Keyword::FirstStrike, Keyword::Trample, Keyword::Lifelink]).0 }>,
    ),
    ..oracle::TITANIC_ULTIMATUM
};
