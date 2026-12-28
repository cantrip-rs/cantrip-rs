use cantrip_api::*;
use cantrip_mechanics::{effects, support, targets, triggers};
use cantrip_oracle as oracle;

const GRANTED: &str = "Whenever this creature deals combat damage to a player, draw a card for each kind of counter on it";

/// "Draw a card for each kind of counter on it" (CR 122.1, 608.2h): the kinds on the creature as this resolves, or as it
/// last was if it has left.
fn draw_for_each_kind_of_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kinds = g.obj(item.object).counter_kinds().count() as u32;
    effects::draw(g, item, kinds)
}

/// "Until end of turn, target creature gains [the trigger] and it can't be blocked this turn." (CR 613.1f, 509.1b): one
/// sentence, one instruction, both on the creature that is the target.
fn go_for_the_goal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        support::enters_support_x("When this artifact enters, support X."),
        ability(
            cost("{3}, {T}"),
            go_for_the_goal,
            "Go for the Goal! \u{2014} {3}, {T}: Until end of turn, target creature gains \"Whenever this creature deals combat damage to a player, draw a card for each kind of counter on it\" and it can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, draw_for_each_kind_of_counter, GRANTED)],
    ..oracle::BLITZBALL_STADIUM
};
