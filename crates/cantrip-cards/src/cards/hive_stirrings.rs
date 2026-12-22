use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 colorless Sliver creature tokens." (CR 111.1, 701.7a): both at once, under the spell's controller.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_two_slivers),
    ..oracle::HIVE_STIRRINGS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];
