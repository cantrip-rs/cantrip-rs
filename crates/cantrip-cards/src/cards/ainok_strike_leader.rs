use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever you attack with this creature and/or your commander" (CR 508.1m, 603.2c, 903.3): the controller declared
/// attackers, and this creature or a creature that is its controller's own commander (`Obj::commander`, never a copy,
/// CR 707.2) is among them. One trigger for the declaration, however many of the two attack.
fn you_attack_with_this_or_your_commander(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if *player == me.controller
                && q.state().attackers.iter().any(|a| a.id == me.source || (q.obj(a.id).commander && q.obj(a.id).owner == me.controller)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "For each opponent, create a 1/1 red Goblin creature token that's tapped and attacking that player" (CR 508.4): the
/// Goblins are created together, as one event, each attacking the opponent its entry names.
fn goblin_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.card_id(&tokens::GOBLIN);
    let entries: Vec<EntersAttacking> =
        g.state().opponents(item.controller).map(|opponent| EntersAttacking::exactly(Target::Player(opponent))).collect();
    g.create_tokens_attacking_each(goblin, item.controller, true, &entries)?;
    Ok(())
}

/// "Creature tokens you control gain indestructible until end of turn" (CR 611.2c, 702.12): the creature tokens its
/// controller controls as it resolves, and none made later.
fn creature_tokens_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::permanents_you_control_where_gain(g, item, &[Keyword::Indestructible], |g, id| g.chars(id).is(CardType::Creature) && g.obj(id).token);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, you_attack_with_this_or_your_commander),
            goblin_for_each_opponent,
            "Whenever you attack with this creature and/or your commander, for each opponent, create a 1/1 red Goblin creature token that's tapped and attacking that player.",
        ),
        ability(SACRIFICE_THIS, creature_tokens_gain_indestructible, "Sacrifice this creature: Creature tokens you control gain indestructible until end of turn."),
    ],
    ..oracle::AINOK_STRIKE_LEADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
