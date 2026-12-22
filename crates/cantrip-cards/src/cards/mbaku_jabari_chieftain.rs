use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks one of your opponents, if that player is the monarch" (CR 508.1b, 603.4): any player's creature,
/// about it, with the player attacked kept for the condition's second reading. An attack on a planeswalker is no attack on the
/// player.
fn a_creature_attacks_your_opponent_the_monarch(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. }
            if q.state().opponents(me.controller).any(|o| o == *p) && q.state().player(*p).monarch =>
        {
            Some(Fired { subject: Target::Object(*attacker), data: [u32::from(p.0), 0] })
        }
        _ => None,
    }
}

/// "That creature gets +1/+1 and gains trample until end of turn" (CR 611.2a), if the player attacked is still the monarch: the
/// intervening "if" is asked again as the ability resolves (CR 603.4).
fn that_creature_gets_1_1_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if g.state().player(PlayerId(item.data[0] as u8)).monarch && targets::permanent(g, creature) {
        instruction(g, |g| {
            pump(g, item.object, creature, 1, 1);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            monarch::target_player_becomes_the_monarch,
            "At the beginning of your end step, if there is no monarch, target opponent becomes the monarch.",
        )
        .condition(monarch::there_is_no_monarch)
        .targets(&[targets::OPPONENT]),
        triggered(
            when_asked(EventMask::ATTACKS, a_creature_attacks_your_opponent_the_monarch),
            that_creature_gets_1_1_and_trample,
            "Whenever a creature attacks one of your opponents, if that player is the monarch, that creature gets +1/+1 and gains trample until end of turn.",
        ),
    ],
    ..oracle::MBAKU_JABARI_CHIEFTAIN
};
