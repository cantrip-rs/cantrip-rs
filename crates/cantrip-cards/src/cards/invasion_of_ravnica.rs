use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Exactly two colors" (CR 105.2): neither colorless, monocolored, nor of three or more colors.
fn exactly_two_colors(chars: &Chars) -> bool {
    chars.colors.0.count_ones() == 2
}

/// "Target nonland permanent an opponent controls that isn't exactly two colors" (CR 115.1, 105.2).
fn opponents_nonland_permanent_not_two_colors(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if q.is_on_battlefield(id)
            && q.controller(id) != asker.controller
            && !q.chars(id).is(CardType::Land)
            && !exactly_two_colors(&q.chars(id)))
}

/// "Whenever you cast a spell that's exactly two colors" (CR 601.2i): its colors as it was cast.
fn you_cast_a_two_color_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && exactly_two_colors(&q.chars(*spell)) => Fired::PLAIN,
        _ => None,
    }
}

/// "Look at the top six cards of your library. You may reveal a card that's exactly two colors from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4)
fn look_at_top_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 6, (0, 1), true, exactly_two_colors, library::Rest::BottomRandom)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_two_color_spell),
        look_at_top_six,
        "Whenever you cast a spell that's exactly two colors, look at the top six cards of your library. You may reveal a card that's exactly two colors from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::GUILDPACT_PARAGON
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target,
        "When this Siege enters, exile target nonland permanent an opponent controls that isn't exactly two colors.",
    )
    .targets(&[target(opponents_nonland_permanent_not_two_colors)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_RAVNICA
};
