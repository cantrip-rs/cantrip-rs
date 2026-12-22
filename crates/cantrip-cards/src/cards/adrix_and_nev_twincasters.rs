use cantrip_api::*;
use cantrip_mechanics::replacements::DOUBLE_TOKENS;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
    ],
    replacements: &[
        // "If one or more tokens would be created under your control, twice that many of those tokens are created instead."
        DOUBLE_TOKENS,
    ],
    ..oracle::ADRIX_AND_NEV_TWINCASTERS
};
