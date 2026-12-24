use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you do, each other player sacrifices a creature", "Pay {cost}", "Don't pay");
const GAIN: Question = Question::new("GainLife", "gain 2 life?", "", "Gain 2 life", "Don't gain life").amount(2);

/// "Whenever you sacrifice a [color] creature" (CR 701.21a, 603.10a): `C` is a `Color` as `u8`, read through the words of this
/// card's text (CR 612.2), and the creature is judged as it last was on the battlefield. One of both colors triggers both
/// abilities, as the ruling says.
fn you_sacrifice_a_creature_of_color<const C: u8>(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = triggers::sacrificed_by(q, me.controller, event)?;
    let chars = q.chars(creature);
    if chars.is(CardType::Creature) && chars.colors.has(q.words(me.source).color(Color::ALL[C as usize])) { Fired::PLAIN } else { None }
}

/// "You may pay 2 life. If you do, each other player sacrifices a creature of their choice." (CR 118.12, 119.4, 701.21a)
fn may_pay_for_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, life(2), &PAY)? {
        each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_creature_of_color::<{ Color::Black as u8 }>),
            may_pay_for_sacrifices,
            "Whenever you sacrifice a black creature, you may pay 2 life. If you do, each other player sacrifices a creature of their choice.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_creature_of_color::<{ Color::Green as u8 }>),
            |g, item| effects::may_gain_life(g, item, &GAIN, 2),
            "Whenever you sacrifice a green creature, you may gain 2 life.",
        ),
    ],
    ..oracle::SAVRA_QUEEN_OF_THE_GOLGARI
};
