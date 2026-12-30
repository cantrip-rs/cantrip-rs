use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_TO_COUNTER: Question = Question::new("Counter", "pay {cost}?", "If you do, {subject} is countered", "Pay {cost}", "Don't pay").no_default();

/// "That spell's mana cost" (CR 202.1), colors included and without cost increases or reductions (the ruling), as a cost to pay: each
/// {X} in it the value chosen for the spell (CR 107.3a), as it is or last was on the stack. None for a spell with no mana cost, a
/// face-down one among them, which can't be paid (CR 118.6).
fn that_spells_mana_cost(q: &dyn Query, spell: ObjectId) -> Option<ManaCost> {
    let chars = q.chars(spell);
    if chars.no_cost() || !q.card(chars.card).has_cost {
        return None;
    }
    let cost = q.mana_cost(spell);
    if cost.x == 0 {
        return Some(cost);
    }
    let x = q.state().left_stack(spell).map_or(q.obj(spell).x, |last| last.x);
    Some(ManaCost { generic: cost.generic + u32::from(cost.x) * u32::from(x), x_defined: true, ..cost })
}

/// "Any other player may pay that spell's mana cost. If a player does, counter the spell" (CR 101.4, 118.12): each player but the
/// one who cast it is asked in turn order (`effects::any_player_may`).
fn any_other_player_may_pay_to_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let caster = PlayerId(item.data[0] as u8);
    let Some(cost) = that_spells_mana_cost(g, spell) else { return Ok(()) };
    effects::any_player_may(
        g,
        item,
        |g, player| Ok(player != caster && g.may_pay(g.item_asker(item, player), spell, of_mana(cost), &PAY_TO_COUNTER)?),
        |g, item| {
            if let Some(spell) = item.subject.object() {
                g.counter(spell);
            }
            Ok(())
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_about_it),
        any_other_player_may_pay_to_counter,
        "Whenever a player casts a spell, any other player may pay that spell's mana cost. If a player does, counter the spell. (Mana cost includes color.)",
    )],
    ..oracle::ICE_CAVE
};
