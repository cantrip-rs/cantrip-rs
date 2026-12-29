use cantrip_api::*;
use cantrip_mechanics::{affinity, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Millicent or another nontoken Spirit you control dies or deals combat damage to a player" (CR 603.2, 510.2, 700.4):
/// "nontoken Spirit you control" qualifies only "another", so Millicent herself counts whatever she is, a token copy included.
fn dies_or_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source, target: Target::Player(_), kind, .. }
            if kind.is_combat()
                && q.controller(source) == me.controller
                && (source == me.source
                    || (!q.obj(source).token && q.chars(source).has_subtype(lands::word(q, me.source, lands::sub(Subtype::Spirit))))) =>
        {
            Fired::PLAIN
        }
        _ => triggers::this_or_another_nontoken_of_subtype_you_control_dies::<{ lands::sub(Subtype::Spirit) }>(q, me, event),
    }
}

/// "Create a 1/1 white Spirit creature token with flying" (CR 111.1).
fn create_a_white_flying_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Spirit) }>],
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DAMAGE.0), dies_or_deals_combat_damage_to_a_player),
        create_a_white_flying_spirit,
        "Whenever Millicent or another nontoken Spirit you control dies or deals combat damage to a player, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::MILLICENT_RESTLESS_REVENANT
};
