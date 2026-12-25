use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target black or red permanent that player controls" (CR 115.1, 105.2): a permanent of the player dealt the damage, the trigger's
/// subject, that is either color, alone or among others. The color words are read through the words of this creature's text (CR 612.2).
fn black_or_red_permanent_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let (words, colors) = (q.words(asker.source), q.chars(id).colors);
    targets::controlled_by_that_player(q, id) && (colors.has(words.color(Color::Black)) || colors.has(words.color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_exile_first_target,
        "Whenever this creature deals combat damage to a player, you may exile target black or red permanent that player controls.",
    )
    .targets(&[target(black_or_red_permanent_that_player_controls)])],
    ..oracle::LIGHTWIELDER_PALADIN
};
