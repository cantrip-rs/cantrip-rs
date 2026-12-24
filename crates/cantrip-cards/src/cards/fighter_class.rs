use cantrip_api::*;
use cantrip_mechanics::{class, library, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Search your library for an Equipment card, reveal it, put it into your hand, then shuffle" (CR 701.23): one may be there and
/// not be found (CR 701.23b).
fn find_an_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::EQUIPMENT_CARD, true)?;
    Ok(())
}

/// "Equip abilities you activate cost {2} less to activate" at level 2 and up (CR 601.2f, 602.2b, 717.2a): generic mana only
/// (CR 118.7a). Every equip ability of a permanent its controller activates, and only an equip ability (CR 702.6a).
fn equip_abilities_cost_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    let equip = q.activated_ability(ability).is_some_and(|d| d.equip);
    let yours = statics::permanent_whose_ability_you_activate(q, source, player, costed).is_some();
    if equip && yours && class::level(q, source) >= 2 { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Up to one target creature blocks it this combat if able" (CR 509.1c, 611.2a): a requirement on the target to block the
/// attacking creature, the ability's subject, for the rest of this combat, obeyed as far as the restrictions allow. Nothing if
/// there is no target, or it is no longer legal (CR 608.2b).
fn must_block_the_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(attacker)) = (targets::object(g, item, 0), item.subject.object()) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::MustBlockAttacker(attacker), Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            find_an_equipment,
            "When this Class enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle.",
        ),
        class::level_two("{1}{R}{W}", "{1}{R}{W}: Level 2"),
        class::level_three("{3}{R}{W}", "{3}{R}{W}: Level 3"),
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS,
            must_block_the_attacker,
            "Whenever a creature you control attacks, up to one target creature blocks it this combat if able.",
        )
        .targets(&[targets::CREATURE.between(0, 1)])
        .only_if(class::level_at_least::<3>),
    ],
    cost_changes: &[equip_abilities_cost_two_less],
    ..oracle::FIGHTER_CLASS
};
