use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

fn an_enchantment_and_nothing_else(q: &dyn Query, card: ObjectId) -> Copiable {
    let values = q.copiable_values(card);
    values.typed(TypeSet::of(&[CardType::Enchantment]), copiable_subtypes(q.card(values.card), Some(&values)))
}

fn may_exile_to_copy_the_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = effects::may_exile_that_creature(g, item)?;
    let copies: Vec<(Copiable, PlayerId)> = exiled.iter().map(|&card| (an_enchantment_and_nothing_else(g, card), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

/// Indestructible while his controller's life total is at most half their starting one (CR 103.4, 604.2). The token is a copy of the card
/// exiled, not of the creature as it was on the battlefield (the ruling), except that it is an enchantment and nothing else (CR
/// 707.9b): `typed` keeps its enchantment types and drops the subtypes of the card types it lost (CR 205.1a, 205.3d). If a merged permanent
/// died, each card exiled is copied (CR 731.3c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        may_exile_to_copy_the_card,
        "Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that card, except it's an enchantment and loses all other card types.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_at_most_half_starting_life,
        statics::have_indestructible,
        "As long as your life total is less than or equal to half your starting life total, Myrkul has indestructible.",
    )],
    ..oracle::MYRKUL_LORD_OF_BONES
};
