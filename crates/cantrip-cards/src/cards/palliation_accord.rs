use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls becomes tapped" (CR 701.26a, 603.2), by any means; the permanent is the subject.
/// The enchantment's controller is `me`, and its opponents are the players who control the creature.
fn creature_an_opponent_controls_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, .. } = event else { return None };
    let id = *permanent;
    if q.chars(id).is(CardType::Creature) && q.state().opponents(me.controller).any(|p| p == q.controller(id)) {
        return Fired::PLAIN;
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::TAPPED, creature_an_opponent_controls_becomes_tapped),
            effects::counters_on_self::<{ CounterKind::Palliation as usize }, 1>,
            "Whenever a creature an opponent controls becomes tapped, put a palliation counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Palliation, 1),
            prevention::next_damage_to_you_this_turn::<1>,
            "Remove a palliation counter from this enchantment: Prevent the next 1 damage that would be dealt to you this turn.",
        ),
    ],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents up to 1 damage",
        ..prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to you this turn.")
    }],
    ..oracle::PALLIATION_ACCORD
};
