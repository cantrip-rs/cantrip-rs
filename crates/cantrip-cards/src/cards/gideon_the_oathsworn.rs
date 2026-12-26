use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Whenever you attack with two or more non-Gideon creatures" (CR 508.3c, 603.2c): each of them, as one batch, when at least two were
/// declared. Only the planeswalker type Gideon makes a creature a Gideon.
fn you_attack_with_two_or_more_non_gideons(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = *event else { return None };
    let counts = |id: ObjectId| q.controller(id) == me.controller && !q.chars(id).has_subtype(Subtype::Gideon);
    if counts(attacker) && q.state().attackers.iter().filter(|a| counts(a.id)).count() >= 2 {
        Fired::about(Target::Object(attacker))
    } else {
        None
    }
}

/// "Put a +1/+1 counter on each of those creatures": the ones declared, whatever they are doing by now.
fn counter_on_each_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacked = g.event_objects(item).to_vec();
    effects::counters_on_each(g, &attacked, CounterKind::PlusOne, 1);
    Ok(())
}

fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::planeswalker_becomes_creature_preventing_damage(
        g,
        item,
        (5, 5),
        Some(ColorSet::of(Color::White)),
        &[Subtype::Soldier],
        Keywords::NONE,
        0,
    );
    Ok(())
}

/// "−9: Exile Gideon and each creature your opponents control." (CR 701.13): together, whatever he is.
fn exile_him_and_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut exiled: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.state().opponents(you).any(|opponent| opponent == g.controller(id)))
        .collect();
    if targets::permanent(g, item.object) && !exiled.contains(&item.object) {
        exiled.push(item.object);
    }
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_with_two_or_more_non_gideons),
            counter_on_each_of_them,
            "Whenever you attack with two or more non-Gideon creatures, put a +1/+1 counter on each of those creatures.",
        )
        .once_per_batch(),
        ability(
            loyalty(2),
            becomes_a_creature,
            "+2: Until end of turn, Gideon becomes a 5/5 white Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn. (He can't attack if he was cast this turn.)",
        ),
        ability(loyalty(-9), exile_him_and_their_creatures, "\u{2212}9: Exile Gideon and each creature your opponents control."),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to him this turn.")],
    ..oracle::GIDEON_THE_OATHSWORN
};
