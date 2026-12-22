use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

fn that_player_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.gain_control(item.object, item.object, player, Duration::Indefinite);
    Ok(())
}

/// "When you gain control of this enchantment from another player" (CR 603.2): it is the ability of the player who now controls it.
/// Casting it takes it from no one.
fn you_gain_control_of_this_from_another_player(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ControlChanged { permanent, from, controller } if *permanent == me.source && *controller == me.controller && *from != me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// The creature and the opponent are chosen as it resolves, before the coin is flipped, and are no targets (the 2004-10-04 ruling).
/// With no creature there is nothing for an opponent to gain, so no opponent is asked for; the coin is flipped all the same. The
/// opponent keeps the creature for good (CR 611.2a).
fn flip_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let creature = if creatures.is_empty() {
        None
    } else {
        choose::select(g, you, item.object, Purpose::Choose, creatures, select::creature_permanents(select::exactly(1)))?.first().copied()
    };
    let opponent = match creature {
        Some(creature) => {
            let opponents = g.state().opponents(you).collect();
            choose::player_about(g, you, item.object, opponents, "GainControlOf", creature)?
        }
        None => None,
    };
    let won = g.flip_coin(you);
    g.end_sentence();
    if let (false, Some(creature), Some(opponent)) = (won, creature, opponent) {
        g.gain_control(item.object, creature, opponent, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_PLAYERS_UPKEEP, that_player_gains_control_of_this,
            "At the beginning of each player's upkeep, that player gains control of this enchantment."),
        triggered(when_asked(EventMask::CONTROL_CHANGED, you_gain_control_of_this_from_another_player), flip_for_a_creature,
            "When you gain control of this enchantment from another player, choose a creature you control and an opponent. Flip a coin. If you lose the flip, that opponent gains control of that creature."),
    ],
    ..oracle::RISKY_MOVE
};
