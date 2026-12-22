use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn." (CR 611.2a, 613.4c): Last Gasp's effect, a spell with one creature target.
/// Cycling {2} (CR 702.29a) and madness {3}{B} (CR 702.35a) are on the card; the cycling draw and the madness cast are the engine's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-3, -3>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    madness: Some(mana("{3}{B}")),
    ..oracle::ICHOR_SLICK
};
