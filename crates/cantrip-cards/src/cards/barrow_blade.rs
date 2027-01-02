use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature blocks or becomes blocked by a creature" (CR 509.1, 509.3b, 603.2): the other creature in the
/// block is the subject, once for each such creature.
fn equipped_creature_blocks_or_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let equipped = q.attached_to(asker.source)?;
    Fired::about(Target::Object(triggers::other_creature_in_block_with_this(q, equipped, event)?))
}

/// "That creature loses all abilities until end of turn." (CR 613.1f, 514.2): nothing if it has left the battlefield.
fn that_creature_loses_all_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object()
        && targets::permanent(g, creature)
    {
        g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, equipped_creature_blocks_or_becomes_blocked),
            that_creature_loses_all_abilities,
            "Whenever equipped creature blocks or becomes blocked by a creature, that creature loses all abilities until end of turn.",
        ),
        attach::equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::BARROW_BLADE
};
