use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures." (CR 508.1m, 701.60a, 701.15a): the
/// target is suspected (`effects::suspect_target`), and then every creature on the battlefield that is suspected, the target and
/// any suspected earlier by anyone, is goaded by Nelly's controller until their next turn (`goad::goad`). A target that is no
/// longer legal (CR 608.2b) is not suspected, but the goading still happens to what is suspected.
fn suspect_target_then_goad_all_suspected(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::suspect_target::<0>(g, item)?;
    g.end_sentence();
    let suspected: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.is_suspected(id) && g.chars(id).is(CardType::Creature)).collect();
    goad::goad_each(g, item, &suspected);
    Ok(())
}

/// "Whenever one or more creatures an opponent controls deal combat damage to one or more of your opponents" (CR 510.2, 603.2c):
/// combat damage of at least 1 dealt to a player other than Nelly Borca's controller by a creature controlled by an opponent of
/// Nelly Borca's controller. Each such creature is a member of the batch (`Fired::about`), and the batch is one trigger
/// (`once_per_batch`), however many of them deal the damage.
fn opponent_creature_hits_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && *p != me.controller && q.controller(*source) != me.controller =>
        {
            Fired::about(Target::Object(*source))
        }
        _ => None,
    }
}

/// "You and the controller of those creatures each draw a card" (CR 121.1): Nelly Borca's controller draws one, and each player who
/// controls one of the batched creatures draws one, once per player however many of their creatures are in the batch.
fn you_and_their_controllers_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut drawers = vec![item.controller];
    for &creature in g.event_objects(item) {
        let controller = g.controller(creature);
        if !drawers.contains(&controller) {
            drawers.push(controller);
        }
    }
    instruction(g, |g| {
        for player in drawers {
            g.draw(player, 1);
        }
    });
    Ok(())
}

const OPPONENT_CREATURE_HITS_AN_OPPONENT: Trigger = when_asked(EventMask::DAMAGE, opponent_creature_hits_an_opponent);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            suspect_target_then_goad_all_suspected,
            "Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures. (A suspected creature has menace and can't block.)",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            OPPONENT_CREATURE_HITS_AN_OPPONENT,
            you_and_their_controllers_draw,
            "Whenever one or more creatures an opponent controls deal combat damage to one or more of your opponents, you and the controller of those creatures each draw a card.",
        )
        .once_per_batch(),
    ],
    ..oracle::NELLY_BORCA_IMPULSIVE_ACCUSER
};
