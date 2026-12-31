use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Surveil 2. Draw a card." The surveil is finished before the draw, so the draw takes the card left on top (CR 701.25a, 121.1).
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::surveil_2_then_draw_a_card), ..oracle::CURATE };
