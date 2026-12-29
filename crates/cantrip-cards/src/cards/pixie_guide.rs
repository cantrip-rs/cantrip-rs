use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

// "Grant an Advantage" is an ability word: flavor with no rules meaning (CR 207.2c).

pub static CARD: CardDef = CardDef {
    dice_rules: &[replacements::you_would_roll],
    ..oracle::PIXIE_GUIDE
};
