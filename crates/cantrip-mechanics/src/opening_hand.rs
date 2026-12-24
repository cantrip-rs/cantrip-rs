//! "You may reveal this card from your opening hand. If you do, [effect]" (CR 103.6b): what revealing the card sets up, for
//! `CardDef::opening_reveal`. Each is a delayed triggered ability, the first of the card's `delayed` list, controlled by the
//! player who revealed the card (CR 603.7g) and independent of where the card is by then. Each copy revealed sets up its own.

use cantrip_api::*;

fn reveal_for_step(g: &mut dyn Game, card: ObjectId, player: PlayerId, step: Step, on_turn_of: Option<PlayerId>) {
    let ability = AbilityRef::delayed(g.obj(card).card, 0);
    g.delayed_trigger(DelayedWhen::Step { step, on_turn_of }, card, player, ability, Target::None);
}

/// "... at the beginning of the first upkeep" (CR 103.6b, 503.1a): the first upkeep of the game, whoever's it is; a skipped one
/// never happens, so the next is the first (CR 614.10). Chancellors of the Dross, the Forge and the Spires print it.
pub fn at_the_first_upkeep(g: &mut dyn Game, card: ObjectId, player: PlayerId) {
    reveal_for_step(g, card, player, Step::Upkeep, None);
}

/// "... at the beginning of your first upkeep" (CR 103.6b, 503.1a): the first upkeep of a turn of the player who revealed it.
/// Sphinx of Foresight and Devourer of Destiny print it.
pub fn at_your_first_upkeep(g: &mut dyn Game, card: ObjectId, player: PlayerId) {
    reveal_for_step(g, card, player, Step::Upkeep, Some(player));
}

/// "... at the beginning of your first main phase of the game" (CR 103.6b, 505.1a): the precombat main phase of the first turn
/// the player who revealed it takes. Chancellor of the Tangle prints it.
pub fn at_your_first_main_phase(g: &mut dyn Game, card: ObjectId, player: PlayerId) {
    reveal_for_step(g, card, player, Step::PrecombatMain, Some(player));
}

/// "... when each opponent casts their first spell of the game" (CR 103.6b, 603.7b): one ability for each opponent of the player
/// who revealed it, each about that opponent and used up by the first spell they cast. The card's `delayed` ability listens
/// with `that_player_casts_a_spell`. Chancellor of the Annex prints it.
pub fn when_each_opponent_casts_their_first_spell(g: &mut dyn Game, card: ObjectId, player: PlayerId) {
    let ability = AbilityRef::delayed(g.obj(card).card, 0);
    let opponents: Vec<PlayerId> = g.state().opponents(player).collect();
    for opponent in opponents {
        g.delayed_trigger(DelayedWhen::WhenEvent, card, player, ability, Target::Player(opponent));
    }
}

/// The player a `when_each_opponent_casts_their_first_spell` ability is about casts a spell (CR 601.2i; a copy is not cast, CR
/// 707.10). The spell is what it is about, and its caster "that player" (`triggers::about_the_spell_and_its_caster`).
pub fn that_player_casts_a_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.event_subject() == Target::Player(player) => {
            crate::triggers::about_the_spell_and_its_caster(spell, player)
        }
        _ => None,
    }
}
