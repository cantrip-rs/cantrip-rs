use cantrip_api::*;
use cantrip_mechanics::{combat::create_attacking_of_your_choice, delayed, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "One or more nontoken creatures attack" (CR 508.3a, 111.1): a nontoken creature declared as an attacker, any player's; the
/// ability triggers once for all that attack together (`once_per_batch`).
fn a_nontoken_creature_attacks(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if !q.obj(*attacker).token => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "Whenever one or more nontoken creatures attack this turn, ..." (CR 603.7b).
fn soldiers_join_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

/// "... create that many 1/1 white Soldier creature tokens that are tapped and attacking." (CR 508.4): as many as nontoken creatures
/// attacked, whether or not they still do, each attacking what its controller chooses.
fn create_that_many_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.event_objects(item).len();
    let soldier = g.card_id(&tokens::SOLDIER);
    create_attacking_of_your_choice(g, item.controller, item.object, soldier, count, true)?;
    Ok(())
}

/// "Create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control." (CR 608.2c): the new Soldier
/// among them.
fn soldier_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, 1)?;
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 1);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Basri Ket emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        soldier_then_counters,
        "At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control.",
    )],
    text: "At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control.",
    ..CardDef::BLANK
};

/// "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Indestructible]).0 }>,
            "+1: Put a +1/+1 counter on up to one target creature. It gains indestructible until end of turn.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-2),
            soldiers_join_this_turn,
            "\u{2212}2: Whenever one or more nontoken creatures attack this turn, create that many 1/1 white Soldier creature tokens that are tapped and attacking.",
        ),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"At the beginning of combat on your turn, create a 1/1 white Soldier creature token, then put a +1/+1 counter on each creature you control.\"",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, a_nontoken_creature_attacks),
        create_that_many_attacking,
        "Whenever one or more nontoken creatures attack this turn, create that many 1/1 white Soldier creature tokens that are tapped and attacking.",
    )
    .once_per_batch()],
    ..oracle::BASRI_KET
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM, &tokens::SOLDIER];
