use cantrip_api::*;
use cantrip_mechanics::{choose, effects, history, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Calix or an enchanted creature you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each
/// such creature. Whether a creature is enchanted, and whose it is, is judged as the damage is dealt (CR 603.10); the Aura may be
/// anyone's. Not at all once its controller has made a token with it this turn (CR 603.2h).
fn calix_or_an_enchanted_creature_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if *from != me.source && !targets::is_enchanted(q, *from) || history::done_this_turn(q, me) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

/// "You may create a token that's a copy of a nonlegendary enchantment you control. Do this only once each turn." (CR 707.2, 603.2h,
/// 608.2d): the enchantment is chosen as the ability resolves, not targeted. A second trigger already on the stack does nothing once
/// the first has made a token; declining, or controlling nothing to copy, spends nothing (the ruling).
fn may_copy_a_nonlegendary_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ASK: Question = Question::new(
        "CopyEnchantment",
        "create a token that's a copy of a nonlegendary enchantment you control?",
        "You choose which next  ·  only once each turn",
        "Create a copy",
        "Don't",
    );
    if g.history().done_by(item) {
        return Ok(());
    }
    let mut enchantments = g.permanents_of(item.controller);
    enchantments.retain(|&id| g.chars(id).is(CardType::Enchantment) && !g.chars(id).supertypes.legendary);
    if enchantments.is_empty() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let rule = select::cards(select::exactly(1)).called("nonlegendary enchantment you control");
    let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::CopyWhich, enchantments, rule)?.first() else { return Ok(()) };
    g.note_done(item);
    g.create_token_copies(chosen, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
            effects::plus_one_counter_on_target,
            "Constellation — Whenever Calix or another enchantment you control enters, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::DAMAGE, calix_or_an_enchanted_creature_deals_combat_damage),
            may_copy_a_nonlegendary_enchantment,
            "Whenever Calix or an enchanted creature you control deals combat damage to a player, you may create a token that's a copy of a nonlegendary enchantment you control. Do this only once each turn.",
        ),
    ],
    ..oracle::CALIX_GUIDED_BY_FATE
};
