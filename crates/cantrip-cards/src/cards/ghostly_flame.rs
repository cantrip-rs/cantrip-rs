use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Black and/or red permanents and spells are colorless sources of damage." A source of damage with at least one of
/// the colors, on the battlefield or the stack, has none of its colors as a source of damage - a multicolored one
/// wholly colorless - while the object keeps them (CR 609.7, 702.16e). The colors are read through this card's own
/// text (CR 612). It is no "you control": every player's sources.
fn black_or_red_permanents_and_spells(q: &dyn Query, asker: &Asker, colors: ColorSet, zone: ZoneKind) -> bool {
    let words = q.words(asker.source);
    matches!(zone, ZoneKind::Battlefield | ZoneKind::Stack) && colors.intersects(ColorSet::of(words.color(Color::Black)).with(words.color(Color::Red)))
}

pub static CARD: CardDef = CardDef { colorless_damage_sources: &[black_or_red_permanents_and_spells], ..oracle::GHOSTLY_FLAME };
