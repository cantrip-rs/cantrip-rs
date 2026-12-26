use cantrip_api::*;
use cantrip_mechanics::{hand, morph, triggers};
use cantrip_oracle as oracle;

/// "You may put a creature card with a morph ability from your hand onto the battlefield face up. If you do, return this creature to its
/// owner's hand." (CR 608.2c-d): megamorph is a morph ability too (CR 702.37b).
fn swap_for_a_creature_card_with_morph(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature_with_morph = |c: &Chars| c.is(CardType::Creature) && c.keywords.has(Keyword::Morph);
    if hand::may_put_onto_battlefield(g, item.controller, item.object, creature_with_morph)?.is_some() {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}{U}")), "Morph {2}{U}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        swap_for_a_creature_card_with_morph,
        "When this creature is turned face up, you may put a creature card with a morph ability from your hand onto the battlefield face up. If you do, return this creature to its owner's hand.",
    )],
    ..oracle::DERMOPLASM
};
