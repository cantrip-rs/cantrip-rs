use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your first enchantment spell each turn" (CR 603.2, 601.2i): no other enchantment spell was cast by
/// Tuvasa's controller this turn, one cast before Tuvasa came to the battlefield included.
fn you_cast_your_first_enchantment(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_an_enchantment(q, me, event)?;
    let enchantment = |chars: &Chars| chars.is(CardType::Enchantment);
    cost_reduction::first_spell_you_cast_this_turn(q, fired.subject.object()?, me.controller, enchantment).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_one_plus_one_per_enchantment_you_control,
        "Tuvasa gets +1/+1 for each enchantment you control.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_your_first_enchantment),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast your first enchantment spell each turn, draw a card.",
    )],
    ..oracle::TUVASA_THE_SUNLIT
};
