use cantrip_api::*;
use cantrip_mechanics::fight::damage_equal_to_power;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to defending player" (CR 508.5, 510.2): the player it attacks, not one its damage
/// was redirected to.
fn deals_combat_damage_to_defending_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *from == source && *amount > 0 && q.defending_player(source) == Some(*p) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "It deals damage equal to its power to each blocking creature" (CR 509.1g, 120.2, 608.2h): every creature blocking as the ability
/// resolves, whichever attacker it blocks, all damaged together. The power is read then too, or as it last was if this creature is gone.
fn damage_each_blocking_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = damage_equal_to_power(g, item.object);
    let blocking = g.state().battlefield().iter().copied().filter(|&id| g.is_blocking(id));
    let hits: Vec<(ObjectId, Target, u32)> = blocking.map(|id| (item.object, Target::Object(id), power)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, deals_combat_damage_to_defending_player),
        damage_each_blocking_creature,
        "Whenever this creature deals combat damage to defending player, it deals damage equal to its power to each blocking creature.",
    )],
    ..oracle::ELECTRYTE
};
