use cantrip_api::*;
use cantrip_mechanics::{poison, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You and target opponent each create a Treasure token" (CR 111.10a, 101.4): both together. With the opponent no longer a legal
/// target the ability does not resolve, and nobody makes one (the ruling).
fn you_and_target_opponent_each_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::you_and_each_create(g, &tokens::TREASURE, item.controller, &[opponent])?;
    Ok(())
}

/// "Whenever an opponent sacrifices a noncreature token" (CR 701.21a, 603.10a): the token as it last was on the battlefield, and the
/// player who then controlled it, who is the ability's subject.
fn an_opponent_sacrifices_a_noncreature_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let token = triggers::sacrificed(event)?;
    let player = q.controller(token);
    let theirs = q.state().opponents(me.controller).any(|opponent| opponent == player);
    if theirs && q.obj(token).token && !q.chars(token).is(CardType::Creature) { Fired::about(Target::Player(player)) } else { None }
}

/// Toxic 2 is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            you_and_target_opponent_each_create_a_treasure,
            "When this creature enters, you and target opponent each create a Treasure token.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponent_sacrifices_a_noncreature_token),
            poison::give::<2>,
            "Whenever an opponent sacrifices a noncreature token, that player gets two poison counters.",
        ),
    ],
    ..oracle::BLOODROOT_APOTHECARY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
