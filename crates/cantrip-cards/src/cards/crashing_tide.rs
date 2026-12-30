use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Draw a card." (CR 400.3, 121.1). A spell whose only target has become illegal does
/// nothing at all (CR 608.2b), so there is no draw then; otherwise the draw follows the bounce.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[creature]);
    effects::draw(g, item, 1)
}

/// "This spell has flash as long as you control a Merfolk" (CR 113.6e, 702.8a): flash the spell itself has on the stack, which
/// what asks for a "spell with flash" sees. Whether it can be cast now is asked as the casting begins (`flash_if`); an
/// opponent's Merfolk does not count.
fn flash_with_a_merfolk(q: &dyn LayerQuery, this: ObjectId, chars: &mut Chars) {
    if q.state().obj(this).zone.is(ZoneKind::Stack) && statics::itself_while_you_control_a::<{ lands::sub(Subtype::Merfolk) }>(q, this, this, chars) {
        chars.keywords = chars.keywords.with(Keyword::Flash);
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    statics: &[static_ability(Layer::Ability, statics::itself, flash_with_a_merfolk, "This spell has flash as long as you control a Merfolk.").own()],
    flash_if: Some(statics::you_control_a::<{ lands::sub(Subtype::Merfolk) }>),
    ..oracle::CRASHING_TIDE
};
