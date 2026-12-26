use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets};
use cantrip_oracle as oracle;

/// "Jeska enters with a loyalty counter on her for each time you've cast a commander from the command zone this game" (CR 614.1c,
/// 903.8): every cast of any commander of yours, this one's own included, whether or not the spell resolved.
fn enters_with_loyalty_for_commanders_cast(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let casts = g
        .history()
        .all()
        .iter()
        .filter(|r| {
            matches!(r.event, Event::Cast(c)
                if c.player == entering.controller && c.from == ZoneKind::Command && g.obj(c.spell).commander_id.is_some())
        })
        .count();
    entering.counters[CounterKind::Loyalty as usize] += casts as i32;
    Ok(())
}

/// "Choose target creature. Until your next turn, if that creature would deal combat damage to one of your opponents, it deals triple
/// that damage to that player instead" (CR 611.2a, 614.1a): a replacement effect of its own each time, so two of them make nine times the
/// damage (CR 614.5).
fn triple_its_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
    g.add_effect(item.object, creature, rule, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

fn it_would_deal_combat_damage_to_an_opponent(q: &dyn Query, asker: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d)
        if d.combat && d.amount > 0 && d.source == affected
            && matches!(d.target, Target::Player(p) if q.state().opponents(asker.controller).any(|o| o == p)))
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_loyalty_for_commanders_cast),
    abilities: &[
        ability(
            loyalty(0),
            triple_its_damage,
            "0: Choose target creature. Until your next turn, if that creature would deal combat damage to one of your opponents, it deals triple that damage to that player instead.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty_minus_x(), effects::x_damage_to_each_target, "\u{2212}X: Jeska deals X damage to each of up to three targets.")
            .targets(&[targets::ANY.between(0, 3)]),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Damage,
        it_would_deal_combat_damage_to_an_opponent,
        |q, asker, _, proposal| replacements::triple_that_damage(q, asker, proposal),
        "deals triple that damage instead",
    )
    .text("Until your next turn, if that creature would deal combat damage to one of your opponents, it deals triple that damage to that player instead.")],
    ..oracle::JESKA_THRICE_REBORN
};
