use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, targets, triggers};
use cantrip_oracle as oracle;

/// Asked about the target itself, so the question names what would be sacrificed.
static SACRIFICE: Question =
    Question::new("Sacrifice", "sacrifice it?", "If you don't, Star Athlete deals 5 damage to you", "Sacrifice it", "Take 5 damage").no_default();

/// "Choose up to one target nonland permanent. Its controller may sacrifice it. If they don't, this creature deals 5 damage to
/// that player." (CR 608.2d, 118.12, 701.21a): the player who controls it as this resolves is asked, only when they can sacrifice
/// it, and is dealt the damage when nothing was sacrificed. With no target chosen there is no such player, and an illegal target
/// is neither sacrificed nor anyone's to be damaged for (the ruling). The damage is this creature's, as it last was if it has
/// left (CR 113.7a).
fn sacrifice_it_or_take_5(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(permanent);
    let sacrificed = g.can_sacrifice(player, permanent)
        && effects::ask_may(g, player, permanent, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(player, &[permanent]).is_empty();
    if !sacrificed {
        g.end_sentence();
        g.damage(item.object, Target::Player(player), 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            sacrifice_it_or_take_5,
            "Whenever this creature attacks, choose up to one target nonland permanent. Its controller may sacrifice it. If they don't, this creature deals 5 damage to that player.",
        )
        .targets(&[targets::NONLAND_PERMANENT.between(0, 1)]),
    ],
    ways: &[blitz::way(mana("{3}{R}"), "Blitz {3}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::STAR_ATHLETE
};
