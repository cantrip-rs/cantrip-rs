use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, other_of_subtype_you_control};
use cantrip_mechanics::{discard_chosen, effects, lands};
use cantrip_oracle as oracle;

/// "Whenever one or more Zombies you control deal combat damage to one or more of your opponents" (CR 510.2, 603.2c): each
/// Zombie that dealt the damage is a member of the batch, which is one trigger.
fn a_zombie_of_yours_hits_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat()
                && *amount > 0
                && q.state().opponents(me.controller).any(|o| o == *p)
                && q.controller(*source) == me.controller
                && q.chars(*source).has_subtype(q.words(me.source).subtype(Subtype::Zombie)) =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

/// "The number of opponents dealt damage this way": the players the batched Zombies dealt combat damage to in this damage step.
/// The ability resolves within that step, whose damage is what the history holds since the step began; an earlier step of
/// first strike damage is not in it.
fn opponents_dealt_damage(g: &dyn Game, item: &StackItem) -> u32 {
    let zombies = g.event_objects(item);
    let history = g.history();
    let this_step: Vec<_> = history.this_turn().iter().rev().take_while(|r| !matches!(r.event, Event::StepBegan { .. })).collect();
    g.state()
        .seats()
        .filter(|&p| p != item.controller)
        .filter(|&p| {
            this_step.iter().any(|r| {
                matches!(r.event, Event::Damage { source, target: Target::Player(to), amount, kind, .. }
                    if to == p && amount > 0 && kind.is_combat() && zombies.contains(&source))
            })
        })
        .count() as u32
}

const DRAW_FOR_THE_OPPONENTS: Question = Question::new("Draw", "draw that many cards?", "One for each opponent dealt damage, then discard that many", "Draw", "Don't draw");

/// "You may draw cards equal to the number of opponents dealt damage this way. If you do, discard that many cards." (CR 121.3,
/// 118.12): the discard follows the choice to draw, and is of that many even if the draws were replaced (the ruling).
fn draw_then_discard_for_the_opponents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = opponents_dealt_damage(g, item);
    if effects::may_draw(g, item.controller, item.object, n, &DRAW_FOR_THE_OPPONENTS)? {
        g.end_sentence();
        discard_chosen(g, item.controller, item.object, n)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>, have_flying, "Other Zombies you control have flying.")],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_zombie_of_yours_hits_an_opponent),
        draw_then_discard_for_the_opponents,
        "Whenever one or more Zombies you control deal combat damage to one or more of your opponents, you may draw cards equal to the number of opponents dealt damage this way. If you do, discard that many cards.",
    )
    .once_per_batch()],
    ..oracle::HORDEWING_SKAAB
};
