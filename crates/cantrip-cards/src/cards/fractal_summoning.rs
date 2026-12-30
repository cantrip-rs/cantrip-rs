use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it" (CR 111.1, 122.1, 107.3).
pub static CARD: CardDef = CardDef { spell: spell(&[], tokens::create_a_fractal_with_x_counters), ..oracle::FRACTAL_SUMMONING };

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
