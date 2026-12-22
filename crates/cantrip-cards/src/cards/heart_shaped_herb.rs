use cantrip_api::*;
use cantrip_mechanics::{effects, select};
use cantrip_oracle as oracle;

/// "If a source an opponent controls would deal damage to you" (CR 615.1, 109.5): each such source's damage on its own.
fn an_opponents_source_would_damage_you(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    let source = q.controller(d.source);
    d.target == Target::Player(asker.controller) && q.state().opponents(asker.controller).any(|o| o == source)
}

/// "You may sacrifice a creature. If you do, return that card to the battlefield under its owner's control with three +1/+1
/// counters on it and you become the monarch." (CR 608.2c, 400.7, 122.6): a token has no card to return, and its sacrifice still
/// makes its controller the monarch.
fn sacrifice_a_creature_to_return_it_and_become_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_permanents(select::up_to(1));
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, rule)?;
    if sacrificed.is_empty() {
        return Ok(());
    }
    for left in sacrificed.permanents() {
        for card in g.found_all_after_move(*left) {
            g.put_onto_battlefield_with_counters(card, g.obj(card).owner, false, &[(CounterKind::PlusOne, 3)])?;
        }
    }
    g.become_monarch(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        sacrifice_a_creature_to_return_it_and_become_the_monarch,
        "{2}, {T}, Sacrifice this artifact: You may sacrifice a creature. If you do, return that card to the battlefield under its owner's control with three +1/+1 counters on it and you become the monarch.",
    )],
    preventions: &[PreventionDef {
        hint: "prevents 1 of the damage",
        applies: an_opponents_source_would_damage_you,
        amount: PreventionAmount::Specific(|_, _, _| 1),
        then: None,
    }],
    ..oracle::HEART_SHAPED_HERB
};
