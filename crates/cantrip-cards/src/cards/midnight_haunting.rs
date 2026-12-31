use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 white Spirit creature tokens with flying." (CR 111.1, 111.4). Instant, so the spirits are made as it resolves.
pub static CARD: CardDef = CardDef { spell: spell(&[], tokens::create_white_flying_spirits::<2>), ..oracle::MIDNIGHT_HAUNTING };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
