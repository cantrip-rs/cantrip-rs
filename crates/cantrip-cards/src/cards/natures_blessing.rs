use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature or that creature gains banding, first strike, or trample" (CR 608.2d): as it resolves,
/// its controller chooses whether the creature gets the counter (the first label) or gains a keyword (the second), and then
/// which of banding, first strike, or trample it gains (labels 2 to 4). The keyword has no duration: it lasts indefinitely
/// (CR 611.2a). If the target is no longer legal, nothing happens (CR 608.2b).
fn counter_or_gain_a_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    if choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        g.add_counters(object, CounterKind::PlusOne, 1);
        return Ok(());
    }
    let keyword = match choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 2), Label::Card(card, 3), Label::Card(card, 4)])? {
        0 => Keyword::Banding,
        1 => Keyword::FirstStrike,
        _ => Keyword::Trample,
    };
    g.add_effect(item.object, object, EffectKind::AddKeywords(Keywords::of(&[keyword])), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}{W}").and(discard_cards(1)), counter_or_gain_a_keyword,
        "{G}{W}, Discard a card: Put a +1/+1 counter on target creature or that creature gains banding, first strike, or trample. (This effect lasts indefinitely. Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a player controls are blocking or being blocked by a creature, that player divides that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)")
        .targets(&[targets::CREATURE])],
    labels: &[
        "Put a +1/+1 counter on that creature",
        "That creature gains banding, first strike, or trample",
        "Banding",
        "First strike",
        "Trample",
    ],
    ..oracle::NATURES_BLESSING
};
