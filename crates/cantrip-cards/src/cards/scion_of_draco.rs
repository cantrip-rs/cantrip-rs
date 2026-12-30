use cantrip_api::*;
use cantrip_mechanics::{domain, statics};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast for each basic land type among lands you control" (CR 601.2f, 118.7a).
fn less_for_each_basic_land_type(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(2 * u32::from(domain::count(q, player)))
}

/// "Each creature you control has vigilance if it's white, hexproof if it's blue, lifelink if it's black, first strike if it's red, and
/// trample if it's green" (CR 613.1f, layer 6): each colour is read as the earlier layers made the creature, through the words of the
/// source's text (CR 612.2). A colorless creature gets none of them.
fn colour_keywords(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let words = q.words(source);
    let colors = chars.colors;
    for (color, keyword) in [
        (Color::White, Keyword::Vigilance),
        (Color::Blue, Keyword::Hexproof),
        (Color::Black, Keyword::Lifelink),
        (Color::Red, Keyword::FirstStrike),
        (Color::Green, Keyword::Trample),
    ] {
        if colors.has(words.color(color)) {
            chars.keywords = chars.keywords.with(keyword);
        }
    }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_basic_land_type],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        colour_keywords,
        "Each creature you control has vigilance if it's white, hexproof if it's blue, lifelink if it's black, first strike if it's red, and trample if it's green.",
    )],
    ..oracle::SCION_OF_DRACO
};
