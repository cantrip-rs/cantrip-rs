use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 1/1 white Spirit creature tokens with flying." (CR 111.1, 111.4). Each {2/W} of the cost is paid with {W} or
/// two generic mana (CR 107.4f).
pub static CARD: CardDef = CardDef { spell: spell(&[], tokens::create_white_flying_spirits::<3>), ..oracle::SPECTRAL_PROCESSION };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
