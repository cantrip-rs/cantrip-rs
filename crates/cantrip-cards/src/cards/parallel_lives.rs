use cantrip_api::*;
use cantrip_mechanics::replacements::DOUBLE_TOKENS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "If an effect would create one or more tokens under your control, it creates twice that many of those tokens instead"
    // (CR 111.1, 614.1a): every token is made by an effect, and whose they would be counts, not whose effect makes them.
    // The tokens made in their place are made as the effect says (tapped and attacking, what it does to them later), and
    // two of it make four times as many (the rulings, CR 614.5).
    replacements: &[DOUBLE_TOKENS],
    ..oracle::PARALLEL_LIVES
};
