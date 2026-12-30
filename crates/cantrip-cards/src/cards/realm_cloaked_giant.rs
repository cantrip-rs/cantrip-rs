use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// The Adventure (CR 715), Cast Off: "Destroy all non-Giant creatures." (CR 701.8a, 101.4).
pub static CAST_OFF: CardDef =
    CardDef { spell: spell(&[], effects::destroy_all_creatures_not_of_subtype::<{ lands::sub(Subtype::Giant) }>), ..oracle::CAST_OFF };

pub static CARD: CardDef = CardDef { adventure: Some(&CAST_OFF), ..oracle::REALM_CLOAKED_GIANT };

pub static EXTRA: &[&CardDef] = &[&CAST_OFF];
