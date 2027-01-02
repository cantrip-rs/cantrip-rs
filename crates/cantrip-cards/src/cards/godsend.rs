use cantrip_api::*;
use cantrip_mechanics::{attach, choose, history, select, statics};
use cantrip_oracle as oracle;

/// "Whenever equipped creature blocks or becomes blocked by one or more creatures" (CR 509.3a, 509.3c, 509.3e), once however many
/// there are and only once each combat (Godsend's 2014-04-26 ruling; Amphibious Kavu's of 2004-10-04 for the same words): as it
/// becomes a blocker; as it becomes blocked with a creature blocking it; and, if an effect had made it blocked with none, as the
/// first creature blocks it. One more creature blocking it later doesn't trigger it. Asked with the history as it was just before
/// the event.
fn equipped_creature_blocks_or_becomes_blocked_by_creatures(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let equipped = q.attached_to(asker.source)?;
    let triggers = match *event {
        Event::Blocks { blocker, declared: true, .. } if blocker == equipped => true,
        Event::BecameBlocked { attacker } if attacker == equipped => !q.creatures_blocking(equipped).is_empty(),
        _ => {
            event.becomes_blocked_by().is_some_and(|(_, attacker)| attacker == equipped)
                && !history::this_combat(q).iter().any(|r| r.event.becomes_blocked_by().is_some_and(|(_, attacker)| attacker == equipped))
        }
    };
    if triggers { Fired::about(Target::Object(equipped)) } else { None }
}

/// "Those creatures" (CR 608.2k): the ones it blocks or that block it as the ability triggers; one that blocks it later is none of them.
fn those_creatures(q: &dyn Query, equipped: Target) -> Vec<ObjectId> {
    let Target::Object(equipped) = equipped else { return Vec::new() };
    let mut those = q.creatures_blocked_by(equipped);
    those.extend(q.creatures_blocking(equipped));
    those
}

/// "You may exile one of those creatures." (CR 608.2d, 607.2a): one still on the battlefield, a creature still or not (CR 608.2k),
/// chosen as the ability resolves and not targeted (the 2014-04-26 ruling), exiled with this Godsend.
fn exile_one_of_those_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut those = g.event_objects(item).to_vec();
    those.retain(|&id| g.is_on_battlefield(id));
    let rule = select::cards(select::up_to(1)).called("creature");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, those, rule)?;
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::BLOCKS.0 | EventMask::BECAME_BLOCKED.0), equipped_creature_blocks_or_becomes_blocked_by_creatures),
            exile_one_of_those_creatures,
            "Whenever equipped creature blocks or becomes blocked by one or more creatures, you may exile one of those creatures.",
        )
        .once_per_batch()
        .members_of(those_creatures),
        attach::equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 3>, "Equipped creature gets +3/+3.")],
    // "Your opponents can't cast spells with the same name as a card exiled with Godsend." (CR 101.2, 607.2a)
    spell_rules: &[statics::opponents_cant_cast_spells_named_as_exiled_card],
    ..oracle::GODSEND
};
