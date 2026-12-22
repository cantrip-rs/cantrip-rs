use cantrip_api::*;
use cantrip_mechanics::{monarch, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature that player controls."
fn creature_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Creature))
}

/// "Gain control of target creature that player controls for as long as they're the monarch" (CR 611.2b): over for good once that
/// player isn't the monarch, and never begun if they already aren't as this resolves. `lasting` has an entry for each seat.
fn gain_control_while_they_are_the_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::AsLongAs(g.card_id(&CARD), they.0));
    Ok(())
}

const fn while_seat_is_the_monarch<const SEAT: u8>() -> Lasting {
    Lasting { text: "that player is the monarch", holds: |q, _| q.state().player(PlayerId(SEAT)).monarch }
}

const WHILE_THEY_ARE_THE_MONARCH: [Lasting; MAX_SEATS] = [
    while_seat_is_the_monarch::<0>(),
    while_seat_is_the_monarch::<1>(),
    while_seat_is_the_monarch::<2>(),
    while_seat_is_the_monarch::<3>(),
    while_seat_is_the_monarch::<4>(),
    while_seat_is_the_monarch::<5>(),
    while_seat_is_the_monarch::<6>(),
    while_seat_is_the_monarch::<7>(),
];

/// "Creatures you control but don't own" (CR 108.3, 109.4) of the static ability.
fn your_creatures_you_dont_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).owner != q.controller(source)
}

/// "... can't be sacrificed" (CR 101.2, 701.21a) of the same creatures.
fn your_creatures_you_dont_own_cant_be_sacrificed(q: &dyn Query, asker: &Asker, permanent: ObjectId) -> bool {
    let it = q.obj(permanent);
    it.controller == asker.controller && it.owner != asker.controller && q.chars(permanent).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            monarch::target_player_becomes_the_monarch,
            "When Garland enters, target opponent becomes the monarch.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            monarch::AN_OPPONENT_BECOMES_THE_MONARCH,
            gain_control_while_they_are_the_monarch,
            "Whenever an opponent becomes the monarch, gain control of target creature that player controls for as long as they're the monarch.",
        )
        .targets(&[target(creature_that_player_controls)]),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_you_dont_own,
        statics::plus_pt::<2, 2>,
        "Creatures you control but don't own get +2/+2 and can't be sacrificed.",
    )],
    sacrifice_bans: &[your_creatures_you_dont_own_cant_be_sacrificed],
    lasting: &WHILE_THEY_ARE_THE_MONARCH,
    ..oracle::GARLAND_ROYAL_KIDNAPPER
};
