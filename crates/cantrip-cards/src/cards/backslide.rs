use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with a morph ability" (CR 702.37a-b): megamorph is a morph ability too, and disguise is not. A face-down creature
/// has no abilities (CR 708.2a), so it is no target.
const CREATURE_WITH_MORPH: TargetSpec = target(|q, asker, t| {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has(Keyword::Morph))
});

/// "Turn target creature with a morph ability face down" (CR 708.2a): a 2/2 creature with no name, text, types or mana cost, the same
/// object as before; its controller may turn it up again for its morph cost (CR 702.37e).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let bare = g.card_id(&intrinsic::MORPHED);
    g.turn_face_down(&[creature], bare);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[CREATURE_WITH_MORPH], effect),
    abilities: &[triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)")],
    ..oracle::BACKSLIDE
};
