use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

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
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_with_mana_value_at_least::<3>),
        roll_for_mathise,
        "Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20. 1-9 | Each player draws a card. 10-19 | You draw a card. 20 | Copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::MATHISE_SURGE_CHANNELER
};
