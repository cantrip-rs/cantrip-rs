use cantrip_api::*;
use cantrip_mechanics::{crew, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly two creatures" (CR 603.4, 702.122e): the
/// creatures tapped to pay for the crew ability that is resolving, not those of an earlier one. That can't change afterwards, so the
/// condition is asked once, as the ability would trigger.
fn first_crewed_by_exactly_two_creatures(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    crew::this_becomes_crewed_for_the_first_time_each_turn(q, me, event)
        .filter(|_| resolving_item(q.state()).is_some_and(|crewing| q.state().members(crewing.members).len() == 2))
}

/// "It gains '[...]' until end of turn" (CR 113.3c, 611.2a, 613.1f): the card's delayed ability 0, as an ability of its own.
fn it_gains_the_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_discard("Ward\u{2014}Discard a card."),
        triggered(
            when_asked(EventMask::BECAME_CREWED, first_crewed_by_exactly_two_creatures).for_the_first_time(),
            it_gains_the_draw,
            "Whenever this Vehicle becomes crewed for the first time each turn, if it was crewed by exactly two creatures, it gains \"Whenever this creature deals combat damage to a player, draw two cards\" until end of turn.",
        ),
        crew::crew(4, "Crew 4"),
    ],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::draw(g, item, 2),
        "Whenever this creature deals combat damage to a player, draw two cards.",
    )],
    ..oracle::MIGHTY_SERVANT_OF_LEUK_O
};
