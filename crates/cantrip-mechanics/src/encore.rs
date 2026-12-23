//! Encore [cost] (CR 702.141a): "[Cost], Exile this card from your graveyard: For each opponent, create a token that's a copy
//! of this card that attacks that opponent this turn if able. The tokens gain haste. Sacrifice them at the beginning of the
//! next end step. Activate only as a sorcery." The cards that print it, such as Impulsive
//! Pilferer and Briarblade Adept, differ only in its cost.
//!
//! A card with encore lists `ability(cost, text)` among its `abilities` and `SACRIFICE` as its first `delayed` ability.

use crate::{delayed, effects};
use cantrip_api::*;

/// "For each opponent, create a token that's a copy of this card that attacks that opponent this turn if able": one for each
/// opponent still in the game as the ability resolves (CR 800.4a), all in one creation (CR 101.4, 603.2c). Each copies the
/// card as it was in the graveyard (CR 608.2h), wherever it is now: exiled, or a commander its owner put into the command zone
/// (CR 903.9a). Attacking that opponent is a requirement on the token (CR 508.1d), no ability of it, for each combat this
/// turn, and on that player only, not a planeswalker of theirs; a token that can't obey it attacks as it likes, or not at all.
/// A token a replacement makes of or for one of the copies (CR 614.1a, Doubling Season) is that opponent's too; one added to the
/// whole event (Quina's Frog) has no opponent to attack, but is one of "the tokens" that gain haste, with no end (CR 611.2a),
/// and are sacrificed.
fn create_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let values = g.copiable_values(item.object);
    let created = g.create_token_copies_for_each(&vec![(values, item.controller); opponents.len()])?;
    instruction(g, |g| {
        for (token, opponent) in created.iter().filter_map(|&(token, place)| Some((token, opponents[place?]))) {
            g.add_effect(item.object, token, EffectKind::MustAttackAt(Target::Player(opponent)), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for &(token, _) in &created {
            effects::gain_haste(g, item.object, token);
        }
    });
    let tokens: Vec<ObjectId> = created.iter().map(|&(token, _)| token).collect();
    if !tokens.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &tokens);
    }
    Ok(())
}

/// Encore, `cost` what is paid besides exiling this card and `text` the line the card prints.
pub const fn ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    crate::copy_from_graveyard::ability(Cost::mana(cost), create_tokens, text)
}

/// "Sacrifice them at the beginning of the next end step" (CR 603.7): the tokens the ability created that its controller
/// controls as this resolves, together. One under another player's control then is not sacrificed (CR 701.21a), and stays.
pub const SACRIFICE: AbilityDef = delayed::SACRIFICE_CREATED;
