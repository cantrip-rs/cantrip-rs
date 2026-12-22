use cantrip_api::*;
use cantrip_mechanics::{delayed, foretell, replacements};
use cantrip_oracle as oracle;

/// "If a permanent you control would be put into a graveyard from the battlefield this turn" (CR 614.1a): asked of every permanent
/// then, whenever it would - destroyed, sacrificed or put there by the rules - not only of those there as the spell resolves.
fn permanent_you_control_would_go_to_a_graveyard(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard) && q.controller(z.object) == asker.controller)
}

/// "Return it to the battlefield under its owner's control at the beginning of the next end step": a delayed triggered ability for
/// each permanent exiled this way (CR 603.7, the ruling), so they return one at a time. A token has ceased to exist by then (CR
/// 111.7), and a merged permanent's one ability returns every card it became (CR 731.3c).
fn return_each_at_the_next_end_step(g: &mut dyn Game, asker: &Asker, _: ObjectId, exiled: &[Replaced]) -> Vec<Together> {
    let ability = AbilityRef::delayed(g.card_id(&CARD), 0);
    for replaced in exiled {
        let Proposal::ZoneChange(z) = replaced.after else { continue };
        let cards: Vec<ObjectId> = g.found_all_after_move(z.object).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
        let when = DelayedWhen::Step { step: Step::End, on_turn_of: None };
        match cards[..] {
            [] => {}
            [card] => g.delayed_trigger(when, asker.source, asker.controller, ability, Target::Object(card)),
            _ => g.delayed_trigger_about(when, asker.source, asker.controller, ability, &cards),
        }
    }
    Vec::new()
}

/// The replacement is about the game for the turn, not about any permanent (CR 611.2), made by the resolving spell for its controller.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{W}")),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        permanent_you_control_would_go_to_a_graveyard,
        replacements::exile_instead_apply_granted,
        "exiles a permanent you control instead, until the next end step",
    )
    .then(return_each_at_the_next_end_step)
    .text("If a permanent you control would be put into a graveyard from the battlefield this turn, exile it instead.")],
    delayed: &[delayed_trigger(delayed::return_subject_to_battlefield, "Return it to the battlefield under its owner's control at the beginning of the next end step.")],
    ..oracle::COSMIC_INTERVENTION
};
