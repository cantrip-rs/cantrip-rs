use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}." (CR 701.21a, 118.12): only an
/// instant or sorcery spell is a legal target (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::counter_first_target_unless_pays::<1>, "Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {1}.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    ..oracle::JUDGES_FAMILIAR
};
