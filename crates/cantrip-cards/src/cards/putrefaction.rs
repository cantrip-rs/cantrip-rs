use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a player casts a green or white spell" (CR 601.2i, 603.2): a spell that is either color, or both, as it stands on the
/// stack, the colors the words of this text (CR 612.2). The trigger is about the player who cast it, the player who discards.
fn a_player_casts_a_green_or_white_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let (colors, words) = (q.chars(*spell).colors, q.words(me.source));
    if colors.has(words.color(Color::Green)) || colors.has(words.color(Color::White)) { Fired::about(Target::Player(*player)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_green_or_white_spell),
        effects::that_player_discards_a_card,
        "Whenever a player casts a green or white spell, that player discards a card.",
    )],
    ..oracle::PUTREFACTION
};
