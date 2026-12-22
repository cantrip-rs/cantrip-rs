use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// One opponent's slot of "for each opponent, exile up to one target permanent that player controls with mana value 3 or greater"
/// (CR 601.2c, 202.3): the core makes a slot for each opponent (`TargetSpec::EACH_OPPONENT`).
fn permanent_the_slots_opponent_controls_with_mana_value_3_or_greater(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && q.mana_value(id) >= 3)
}

const FOR_EACH_OPPONENT: TargetSpec = target(permanent_the_slots_opponent_controls_with_mana_value_3_or_greater)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Permanent {player} controls to exile");

fn exile_them_and_their_controllers_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    let exiled = g.exile_all(&permanents);
    g.end_sentence();
    effects::each_ones_controller_draws(g, &permanents, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_them_and_their_controllers_draw,
            "When King Solomon's Frogs enters, if you cast it, for each opponent, exile up to one target permanent that player controls with mana value 3 or greater. For each permanent exiled this way, its controller draws a card.",
        )
        .condition(triggers::if_you_cast_it)
        .targets(&[FOR_EACH_OPPONENT]),
        ability(cost("{3}, {T}").and(EXILE_THIS), effects::become_monarch, "{3}, {T}, Exile King Solomon's Frogs: You become the monarch."),
    ],
    ..oracle::KING_SOLOMONS_FROGS
};
