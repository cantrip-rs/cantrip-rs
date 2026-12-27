use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "That player gets two rad counters whenever they cast a spell": the delayed ability's event, a spell cast by the player it
/// was made about, carried as its chosen value (CR 603.7c).
fn that_player_casts_a_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, .. } if q.delayed_chosen() == Some(ChosenValue::Number(u32::from(player.0))) => Fired::PLAIN,
        _ => None,
    }
}

fn that_player_gets_two_rad_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.give_rad(player, 2);
    }
    Ok(())
}

/// "Whenever equipped creature attacks, until the end of defending player's next turn, that player gets two rad counters
/// whenever they cast a spell." (CR 508.5, 603.7b, 611.2a): a delayed triggered ability about the player the creature attacks,
/// or the controller of the planeswalker it attacks, for the rest of this turn and that player's next turn.
fn watch_the_defending_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let Some(player) = g.defending_player(attacker) else { return Ok(()) };
    let after = g.state().turn.number;
    g.delayed_trigger_carrying(
        DelayedWhen::ThroughNextTurnOf { player, after },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Player(player),
        ChosenValue::Number(u32::from(player.0)),
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
            watch_the_defending_player,
            "Whenever equipped creature attacks, until the end of defending player's next turn, that player gets two rad counters whenever they cast a spell.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, that_player_casts_a_spell),
        that_player_gets_two_rad_counters,
        "That player gets two rad counters whenever they cast a spell.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_intimidate, "Equipped creature has intimidate."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 0>, "Equipped creature gets +3/+0.").continues(),
    ],
    ..oracle::NUKA_NUKE_LAUNCHER
};
