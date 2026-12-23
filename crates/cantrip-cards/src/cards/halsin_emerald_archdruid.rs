use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "{1}: Until end of turn, target token you control becomes a green Bear creature with base power and toughness 4/4 in addition to
/// its other colors and types." The green color and the Bear creature type are added to the token's own, not set in place of them,
/// and its base power and toughness are 4/4; the effect lasts until end of turn, as the ability states (CR 611.2a).
fn becomes_a_green_bear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(token) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, token, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
        let words = g.words(item.object);
        g.add_effect(item.object, token, EffectKind::AddSubtype(words.subtype(Subtype::Bear)), Duration::EndOfTurn);
        g.add_effect(item.object, token, EffectKind::AddColors(ColorSet::of(words.color(Color::Green))), Duration::EndOfTurn);
        g.add_effect(item.object, token, EffectKind::SetPt(4, 4), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), becomes_a_green_bear, "{1}: Until end of turn, target token you control becomes a green Bear creature with base power and toughness 4/4 in addition to its other colors and types.")
        .targets(&[targets::TOKEN_YOU_CONTROL])],
    ..oracle::HALSIN_EMERALD_ARCHDRUID
};
