use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever Carth enters or a planeswalker you control dies" (CR 603.6a, 603.10a, 700.4).
fn enters_or_a_planeswalker_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event)
        .or_else(|| triggers::of_types_you_control_dies::<{ triggers::types::PLANESWALKER }>(q, me, event))
}

/// "Look at the top seven cards of your library. You may reveal a planeswalker card from among them and put it into your hand. Put
/// the rest on the bottom of your library in a random order."
fn find_a_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 7, (0, 1), true, |c| c.is(CardType::Planeswalker), Rest::BottomRandom)?;
    Ok(())
}

/// "Planeswalkers' loyalty abilities you activate cost an additional [+1] to activate" (CR 606.5, 601.2f): a planeswalker's,
/// whoever controls it, activated by Carth's controller, and not a loyalty ability of a permanent that is no planeswalker.
fn planeswalkers_loyalty_abilities_you_activate_cost_one_up_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Ability(object, ability, _)
            if player == q.controller(source)
                && q.activated_ability(ability).is_some_and(|def| def.is_loyalty_ability())
                && q.chars(object).is(CardType::Planeswalker) =>
        {
            CostDelta::loyalty(1)
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, enters_or_a_planeswalker_you_control_dies),
        find_a_planeswalker,
        "Whenever Carth enters or a planeswalker you control dies, look at the top seven cards of your library. You may reveal a planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    cost_changes: &[planeswalkers_loyalty_abilities_you_activate_cost_one_up_more],
    ..oracle::CARTH_THE_LION
};
