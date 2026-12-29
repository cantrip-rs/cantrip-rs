use cantrip_api::*;
use cantrip_mechanics::replacements::{bottom_of_its_owners_library_instead_apply, this_would_die};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        this_would_die,
        bottom_of_its_owners_library_instead_apply,
        "puts it on the bottom of its owner's library instead of letting it die",
    )],
    ..oracle::NISSAS_CHOSEN
};
