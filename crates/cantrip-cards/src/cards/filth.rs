use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::your_creatures_while_you_control_subtype;
use cantrip_oracle as oracle;

/// "... have swampwalk" (CR 702.14, 613.1f), the land type read through this card's text (CR 612.2).
fn have_swampwalk(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let walk = q.words(source).keywords(Keywords::of(&[Keyword::Swampwalk]));
    chars.keywords = Keywords(chars.keywords.0 | walk.0);
}

/// Swampwalk is printed. "As long as this card is in your graveyard and you control a Swamp, creatures you control have
/// swampwalk" (CR 604.1, 113.6b).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_while_you_control_subtype::<{ sub(Subtype::Swamp) }>,
        have_swampwalk,
        "As long as this card is in your graveyard and you control a Swamp, creatures you control have swampwalk.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::FILTH
};
