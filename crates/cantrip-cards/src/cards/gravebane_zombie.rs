use cantrip_api::*;
use cantrip_mechanics::replacements::{this_would_die, top_of_its_owners_library_instead_apply};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        this_would_die,
        top_of_its_owners_library_instead_apply,
        "puts it on top of its owner's library instead of letting it die",
    )],
    ..oracle::GRAVEBANE_ZOMBIE
};
