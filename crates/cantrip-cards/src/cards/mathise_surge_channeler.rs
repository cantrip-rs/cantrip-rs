use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell with mana value 3 or greater" (CR 603.2): `triggers::you_cast_instant_or_sorcery`,
/// and the spell's mana value (CR 202.3) is 3 or more. The spell rides along as the trigger's subject ("that spell").
fn cast_instant_or_sorcery_of_mana_value_three_or_more(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_instant_or_sorcery(q, me, event)?;
    let spell = fired.subject.object()?;
    (q.mana_value(spell) >= 3).then_some(fired)
}

/// "Roll a d20. 1—9 | Each player draws a card. 10—19 | You draw a card. 20 | Copy that spell. You may choose new targets for the copy"
/// (CR 707.10, 707.10c): the copy is not cast, and is made by `copy::copy_the_cast_spell`.
fn roll_for_mathise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::each_player_draws_a_card(g, item),
        10..=19 => effects::draw_a_card(g, item),
        20 => copy::copy_the_cast_spell(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, cast_instant_or_sorcery_of_mana_value_three_or_more),
        roll_for_mathise,
        "Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20. 1-9 | Each player draws a card. 10-19 | You draw a card. 20 | Copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::MATHISE_SURGE_CHANNELER
};
