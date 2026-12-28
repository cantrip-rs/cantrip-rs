use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "Whenever a player casts a spell, if no mana was spent to cast that spell" (CR 603.4, 601.2h): any player, this card's
/// controller too. A spell that costs {0}, or {X} with X of 0, or one cast for free spent none; what was spent on an additional
/// or alternative cost counts. A copy is not cast. What was spent is settled as the spell is cast, so the "if" is asked here once.
fn a_player_casts_a_spell_without_spending_mana(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.obj(spell).spent.total() == 0 => Fired::about(Target::Player(player)),
        _ => None,
    }
}

/// "Your opponents can't gain life this turn" (CR 119.7, 611.2a): a rule about the players who are opponents as it resolves,
/// whatever becomes of this enchantment; life already gained stays (the ruling).
fn opponents_cant_gain_life_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for p in opponents {
            g.add_effect(item.object, item.object, EffectKind::CantGainLife(p), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_PLAYERS_UPKEEP,
            |g, item| effects::damage_that_player(g, item, 1),
            "At the beginning of each player's upkeep, this enchantment deals 1 damage to them.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, a_player_casts_a_spell_without_spending_mana),
            |g, item| effects::damage_that_player(g, item, 5),
            "Whenever a player casts a spell, if no mana was spent to cast that spell, this enchantment deals 5 damage to that player.",
        ),
        ability(cost("{R}"), opponents_cant_gain_life_this_turn, "{R}: Your opponents can't gain life this turn."),
    ],
    ..oracle::ROILING_VORTEX
};
