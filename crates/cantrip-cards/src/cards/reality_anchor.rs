use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature loses shadow until end of turn. Draw a card." (CR 611.2a, 613.1f, 702.28): the target loses shadow
/// until the turn ends, then the spell's controller draws. With the target gone the spell doesn't resolve (CR 608.2b).
fn lose_shadow_until_end_of_turn_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Shadow])), Duration::EndOfTurn);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], lose_shadow_until_end_of_turn_and_draw),
    ..oracle::REALITY_ANCHOR
};
