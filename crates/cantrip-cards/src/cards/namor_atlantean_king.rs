use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Namor attacks a player who has more life than you" (CR 508.1, 119): Namor is declared as an attacker of a player, not
/// of a planeswalker or battle, whose life total is greater than his controller's then. The life totals are part of the event, not
/// an intervening "if", so nothing is asked again as it resolves (CR 603.4). The subject is "that player".
fn he_attacks_a_player_with_more_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *attacker == me.source && q.state().player(*p).life > q.state().player(me.controller).life => {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "Other creatures you control attacking that player get +2/+0 until end of turn" (CR 611.2c): those attacking the player
/// themselves, not a planeswalker they control, as the ability resolves.
fn others_attacking_that_player_get_two_zero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (source, you, that_player) = (item.object, item.controller, item.subject);
    let attacks_them = |g: &dyn Game, id: ObjectId| g.state().attackers.iter().any(|a| a.id == id && a.target == that_player);
    effects::pump_creatures_where(g, source, |g, id| id != source && g.controller(id) == you && attacks_them(g, id), 2, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            tokens::create_a_merfolk,
            "Whenever you cast a noncreature spell, create a 1/1 blue Merfolk creature token.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, he_attacks_a_player_with_more_life),
            others_attacking_that_player_get_two_zero,
            "Whenever Namor attacks a player who has more life than you, other creatures you control attacking that player get +2/+0 until end of turn.",
        ),
    ],
    ..oracle::NAMOR_ATLANTEAN_KING
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK];
