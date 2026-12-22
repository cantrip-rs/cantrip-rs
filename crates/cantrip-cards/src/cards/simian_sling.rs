use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::reconfigure;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "Whenever this creature or equipped creature becomes blocked" (CR 509.1h, 603.2): once however many creatures block it. The
/// blocked creature is the trigger's subject.
fn this_or_equipped_creature_becomes_blocked(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker } if *attacker == source || q.attached_to(source) == Some(*attacker) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "It deals 1 damage to defending player" (CR 508.5, 120.3): the blocked creature deals it, not the Sling attached to it, to the
/// player that creature attacked.
fn it_deals_1_damage_to_defending_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject
        && let Some(defending) = g.defending_player(it)
    {
        g.damage(it, Target::Player(defending), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_BLOCKED, this_or_equipped_creature_becomes_blocked),
            it_deals_1_damage_to_defending_player,
            "Whenever this creature or equipped creature becomes blocked, it deals 1 damage to defending player.",
        ),
        reconfigure::attach(mana("{2}"), "Reconfigure {2} ({2}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}"), "Reconfigure {2} ({2}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
    ],
    reconfigure: true,
    ..oracle::SIMIAN_SLING
};
