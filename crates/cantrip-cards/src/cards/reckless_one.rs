use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Reckless One's power and toughness are each equal to the number of Goblins on the battlefield" (CR 613.4a, 604.3): every
/// player's Goblin permanents, a Kindred one that is no creature too, the Reckless One among them. "Goblin" is read through
/// this card's text (CR 612.2).
fn goblins_on_the_battlefield(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let goblin = q.words(source).subtype(Subtype::Goblin);
    let count = q.state().battlefield().iter().filter(|&&id| q.chars(id).has_subtype(goblin)).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

/// Haste is a core keyword.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        goblins_on_the_battlefield,
        "Reckless One's power and toughness are each equal to the number of Goblins on the battlefield.",
    )
    .lost_pt(0, 0)],
    ..oracle::RECKLESS_ONE
};
