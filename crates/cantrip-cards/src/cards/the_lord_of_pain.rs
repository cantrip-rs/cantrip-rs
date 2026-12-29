use cantrip_api::*;
use cantrip_mechanics::{statics, targets};
use cantrip_oracle as oracle;

/// "Whenever a player casts their first spell each turn" (CR 601.2i, 603.2): the first spell that player has cast this turn
/// (`Event::SpellCast::nth`, counted from the turn's start, a spell cast before this arrived included). The trigger is about
/// that player, whom the target must not be; `data[0]` is the spell.
fn a_player_casts_their_first_spell(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, nth: 1, .. } => Some(Fired { subject: Target::Player(player), data: [spell.0, 0] }),
        _ => None,
    }
}

/// "Choose another target player": any player but the one who cast the spell (ruling 2024-09-20), this ability's controller
/// included.
fn a_player_other_than_the_caster(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PLAYER.filter)(q, asker, t) && t != q.event_subject()
}

/// "The Lord of Pain deals damage equal to that spell's mana value to the chosen player." (CR 202.3e, 608.2h): the value chosen
/// for X counts (ruling), and a spell that has left the stack is read as it last was there.
fn deal_damage_of_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let amount = g.mana_value(ObjectId(item.data[0]));
    g.damage(item.object, Target::Player(player), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[statics::opponents_cant_gain_life],
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_their_first_spell),
        deal_damage_of_mana_value,
        "Whenever a player casts their first spell each turn, choose another target player. The Lord of Pain deals damage equal to that spell's mana value to the chosen player.",
    )
    .targets(&[target(a_player_other_than_the_caster).labelled("Another player")])],
    ..oracle::THE_LORD_OF_PAIN
};
