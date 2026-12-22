use cantrip_api::*;
use cantrip_mechanics::{choose, sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "Whenever a source an opponent controls deals damage to this creature" (CR 603.2, 120.2, 120.8): as
/// `triggers::a_source_deals_damage_to_this`, for a source an opponent of this creature's controller controlled as it dealt
/// the damage. The source is the trigger's subject.
fn an_opponents_source_deals_damage_to_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { controller, .. } = event else { return None };
    q.state().opponents(me.controller).any(|p| p == *controller).then(|| triggers::a_source_deals_damage_to_this(q, me.source, event))?
}

/// "That source's controller loses that much life unless they sacrifice that many permanents of their choice" (CR 118.12a,
/// 608.2d, 701.21a): the player who controls the source as this resolves, or who last did (CR 608.2h). They sacrifice that many or
/// lose that much, never some of each; one who can't sacrifice that many loses the life without being asked.
fn loses_life_unless_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = item.subject.object() else { return Ok(()) };
    let much = item.matched_damage_amount();
    let player = g.controller(source);
    let permanents: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.can_sacrifice(player, id)).collect();
    let card = g.card_id(&CARD);
    if permanents.len() >= much as usize && choose::one_of(g, player, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0 {
        sacrifice_one_of(g, player, item.object, much, permanents)?;
    } else {
        g.lose_life(player, much as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, an_opponents_source_deals_damage_to_this),
        loses_life_unless_sacrifices,
        "Whenever a source an opponent controls deals damage to this creature, that source's controller loses that much life unless they sacrifice that many permanents of their choice.",
    )
    .damage_amount()],
    labels: &["Sacrifice that many permanents", "Lose that much life"],
    madness: Some(mana("{3}{B}{B}")),
    ..oracle::ARCHFIEND_OF_SPITE
};
