use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature. It gains deathtouch and indestructible until end of turn." (CR 603.4, 122.1, 611.2a):
/// the "if" is asked again; two sentences, both on the creature that attacked, and nothing if it has left (CR 400.7).
fn counter_and_keywords(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !triggers::no_opponent_has_more_life(g, item.controller, player) {
        return Ok(());
    }
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    if g.is_on_battlefield(item.object) {
        let keywords = Keywords::of(&[Keyword::Deathtouch, Keyword::Indestructible]);
        g.add_effect(item.object, item.object, EffectKind::AddKeywords(keywords), Duration::EndOfTurn);
    }
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_a_player_no_opponent_outlives),
        counter_and_keywords,
        "Whenever this creature attacks a player, if no opponent has more life than that player, put a +1/+1 counter on this creature. It gains deathtouch and indestructible until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever this creature attacks a player, if no opponent has more life than that player, put a +1/+1 counter on this creature. It gains deathtouch and indestructible until end of turn.\"",
    )],
    ..oracle::AGENT_OF_THE_SHADOW_THIEVES
};
