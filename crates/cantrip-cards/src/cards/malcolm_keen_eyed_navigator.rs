use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_oracle as oracle;

/// "Whenever one or more Pirates you control deal damage to your opponents" (CR 120.3, 603.2c): any damage, combat or not, from a
/// Pirate its controller controls, to an opponent as a player. Each such Pirate is a member of the batch, which is one trigger
/// (`once_per_batch`). It carries where in the history the batch begins: a matcher sees the history as it was before the batch.
fn pirate_you_control_deals_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(p), amount, controller, .. }
            if *amount > 0
                && *controller == me.controller
                && q.chars(*source).has_subtype(q.words(me.source).subtype(Subtype::Pirate))
                && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Some(Fired { subject: Target::Object(*source), data: [q.history().head(), 0] })
        }
        _ => None,
    }
}

/// "You create a Treasure token for each opponent dealt damage" (CR 111.10a): the players other than the controller whom the
/// batched Pirates dealt damage in that batch, each counted once however many of them hit that player. The batch is the damage
/// from where it began up to the next step or to what something else did.
fn a_treasure_for_each_opponent_dealt_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pirates = g.event_objects(item);
    let since = g.history().all().iter().skip(item.data[0] as usize).skip_while(|r| !matches!(r.event, Event::Damage { .. }));
    let mut cause = None;
    let mut hit: Vec<PlayerId> = Vec::new();
    for r in since.take_while(|r| r.cause == *cause.get_or_insert(r.cause) && !matches!(r.event, Event::StepBegan { .. })) {
        if let Event::Damage { source, target: Target::Player(p), amount, .. } = r.event
            && amount > 0
            && pirates.contains(&source)
            && p != item.controller
            && !hit.contains(&p)
        {
            hit.push(p);
        }
    }
    tokens::create_by_rule(g, item.controller, &TREASURE, hit.len() as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, pirate_you_control_deals_damage_to_an_opponent),
        a_treasure_for_each_opponent_dealt_damage,
        "Whenever one or more Pirates you control deal damage to your opponents, you create a Treasure token for each opponent dealt damage. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )
    .once_per_batch()],
    ..oracle::MALCOLM_KEEN_EYED_NAVIGATOR
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
