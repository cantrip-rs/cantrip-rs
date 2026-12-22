use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Whenever enchanted player draws a card" (CR 121.2, 603.2c): each card the player this Aura is attached to draws, that player
/// the trigger's subject ("they").
fn enchanted_player_draws(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if q.obj(me.source).attached_player == Some(*player) => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "They lose 2 life and you gain 2 life" (CR 119.3): the subject player loses, the Aura's controller gains.
fn subject_loses_2_you_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.lose_life(player, 2);
    }
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DREW, enchanted_player_draws),
        subject_loses_2_you_gain_2,
        "Whenever enchanted player draws a card, they lose 2 life and you gain 2 life.",
    )],
    enchant: Some(targets::PLAYER),
    madness: Some(mana("{3}{B}")),
    ..oracle::CURSE_OF_FOOLS_WISDOM
};
