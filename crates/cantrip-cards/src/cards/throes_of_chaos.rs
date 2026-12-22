use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Cascade is the keyword's own trigger. Retrace is printed (CR 702.81a): the card carries the keyword, so a cast from
/// the graveyard discards a land card as an additional cost. The sorcery has no effect of its own, so it takes no spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    keywords: Keywords::of(&[Keyword::Retrace]),
    ..oracle::THROES_OF_CHAOS
};
