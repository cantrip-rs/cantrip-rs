use cantrip_api::*;
use cantrip_mechanics::{choose, select, spent, targets};
use cantrip_oracle as oracle;

/// "Target permanent that player controls with an even mana value. (Zero is even.)" (CR 115.1, 202.3): of the opponent the slot is for. A
/// land's mana value is zero.
fn permanent_with_an_even_mana_value_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && choose::mana_value_of_quality(q, id, false))
}

/// "For each opponent, exile up to one target permanent that player controls with an even mana value." (CR 608.2b, 701.13a): the targets
/// still legal, together.
///
/// "Adamant — If at least three colorless mana was spent to cast this spell, return a permanent card with an odd mana value from your graveyard
/// to the battlefield." (CR 207.2c, 110.4a, 608.2d): not a target and not a "may", so one is chosen as the spell resolves if there is one.
fn exile_even_then_return_odd(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.exile_all(&targets::legal_objects(g, item));
    if spent::three::<{ Mana::C as u8 }>(g, item.object) {
        let odd: Vec<ObjectId> = g
            .state()
            .graveyard_cards(you)
            .filter(|&card| choose::mana_value_of_quality(g, card, true))
            .collect();
        let rule = Selection::of(select::as_many_as_can(1), &[select::PERMANENT_CARD]);
        if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, odd, rule)?.first() {
            g.put_onto_battlefield(card, you, false)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[target(permanent_with_an_even_mana_value_the_slots_opponent_controls)
            .between(0, TargetSpec::EACH_OPPONENT)
            .labelled("Exile up to one target permanent {player} controls with an even mana value")],
        exile_even_then_return_odd,
    ),
    ..oracle::DESECRATE_REALITY
};
