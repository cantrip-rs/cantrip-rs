use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, statics};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a planeswalker" (CR 510.2, 603.2): the planeswalker the damage was
/// dealt to is the trigger's subject, so "destroy that planeswalker" finds it as the ability resolves.
fn creature_you_control_deals_combat_damage_to_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(planeswalker), amount, kind, .. }
            if kind.is_combat()
                && *amount > 0
                && q.controller(*from) == me.controller
                && q.chars(*from).is(CardType::Creature)
                && q.chars(*planeswalker).is(CardType::Planeswalker) =>
        {
            Fired::about(Target::Object(*planeswalker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_in_your_party],
    statics: &[static_ability(
        Layer::Ability,
        statics::other_creatures_you_control,
        statics::have_deathtouch,
        "Other creatures you control have deathtouch.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_planeswalker),
        effects::destroy_subject,
        "Whenever a creature you control deals combat damage to a planeswalker, destroy that planeswalker.",
    )],
    ..oracle::ZAGRAS_THIEF_OF_HEARTBEATS
};
