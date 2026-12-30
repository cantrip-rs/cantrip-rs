use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// A multicolored spell (CR 105.2b), as it was cast.
fn multicolored(chars: &Chars) -> bool {
    chars.colors.0.count_ones() >= 2
}

/// "Whenever a player casts their first multicolored spell each turn" (CR 603.2, 601.2i): every player's own first, asked of the
/// turn's casts, so one cast before the Chronicler arrived counts. The caster is the subject.
fn a_player_casts_their_first_multicolored_spell(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if cost_reduction::first_spell_you_cast_this_turn(q, spell, player, multicolored) => {
            Fired::about(Target::Player(player))
        }
        _ => None,
    }
}

/// "Each other player draws a card." (CR 121.2c): every player but the caster, the Chronicler's controller among them, in turn
/// order from the active player.
fn each_other_player_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    for player in g.state().apnap().filter(|&p| p != caster).collect::<Vec<_>>() {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_their_first_multicolored_spell),
        each_other_player_draws,
        "Whenever a player casts their first multicolored spell each turn, each other player draws a card.",
    )],
    ..oracle::ZENITH_CHRONICLER
};
