use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_this, fight::this_fights_first_target, library, targets};
use cantrip_oracle as oracle;

/// "Choose a player at random. When you do, ..." (CR 603.12): any player still in the game, you included; the reflexive ability is about
/// that player.
fn choose_a_player_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    if let Some(player) = library::random_of(g, &players) {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Player(player));
    }
    Ok(())
}

/// "Another target creature that player controls": not Strax, whom the player chosen may control.
fn another_creature_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::creature_that_player_controls(q, asker, t)
}

/// "Whenever Strax deals damage to a creature" (CR 120.3, 603.2): any damage of its own, once for each creature it damages.
fn deals_damage_to_a_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), amount, .. }
            if *from == source && *amount > 0 && q.chars(*id).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}").and(sacrifice(1, targets::filters::artifact)),
            choose_a_player_at_random,
            "Grenades! \u{2014} {2}, {T}, Sacrifice an artifact: Choose a player at random. When you do, Strax fights another target creature that player controls.",
        ),
        triggered(
            when(EventMask::DAMAGE, deals_damage_to_a_creature),
            plus_one_counter_on_this,
            "Glory of Battle \u{2014} Whenever Strax deals damage to a creature, put a +1/+1 counter on Strax.",
        ),
    ],
    delayed: &[delayed_trigger(this_fights_first_target, "When you do, Strax fights another target creature that player controls.")
        .targets(&[target(another_creature_that_player_controls)])],
    ..oracle::STRAX_SONTARAN_NURSE
};
