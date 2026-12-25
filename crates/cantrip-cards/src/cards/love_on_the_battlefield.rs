use cantrip_api::*;
use cantrip_mechanics::{attach, effects, history};
use cantrip_oracle as oracle;

/// "Whenever you attack with exactly two creatures" (CR 508.3d, 603.2): your declaration of two attackers, whoever and whatever each
/// of them attacks.
fn you_attack_with_exactly_two(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count, .. } if *player == me.controller && *count == 2 => Fired::PLAIN,
        _ => None,
    }
}

/// "Those creatures gain first strike until end of turn, then draw a card. Whenever either of those creatures deals combat damage to
/// a player this combat, ..." (CR 611.2c, 121.1, 603.7): attackers are declared once a combat, so "those creatures" are the ones
/// declared as attackers this combat, one that has left combat since included. The delayed ability lasts this combat alone, not a
/// later one of the turn.
fn attackers_gain_first_strike_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let those: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| history::attacked_this_combat(g, id)).collect();
    g.one_instruction(&mut |g| {
        for &creature in &those {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
        }
        Ok(())
    })?;
    g.end_sentence();
    effects::draw_a_card(g, item)?;
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::ThisCombat, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "Whenever either of those creatures deals combat damage to a player" (CR 510.2): that creature is the trigger's subject, whoever
/// controls it by now.
fn either_deals_combat_damage_to_a_player(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && history::attacked_this_combat(q, *source) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_exactly_two),
        attackers_gain_first_strike_then_draw,
        "Whenever you attack with exactly two creatures, those creatures gain first strike until end of turn, then draw a card.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, either_deals_combat_damage_to_a_player),
        |g, item| attach::put_counter_on_that_creature(g, item, CounterKind::PlusOne),
        "Whenever either of those creatures deals combat damage to a player this combat, put a +1/+1 counter on it.",
    )],
    ..oracle::LOVE_ON_THE_BATTLEFIELD
};
