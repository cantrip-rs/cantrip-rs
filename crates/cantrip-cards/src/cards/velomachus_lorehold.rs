use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. You may cast an instant or sorcery spell with mana value less than or equal to
/// Velomachus Lorehold's power from among them without paying its mana cost. Put the rest on the bottom of your library in a
/// random order." (CR 608.2g, 608.2h, 118.9): the power as the ability resolves, or as it last was; the mana value and types are
/// the spell's (CR 601.3e, 709.3b). It is cast now or not at all, with X as zero (the rulings).
fn look_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 7);
    g.look_at(you, &looked);
    let power = targets::power_or_last_known(g, item.object);
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &looked,
        1,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |g, card, w| {
            let spell = g.chars_as_cast(card, w.way, you);
            (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && i64::from(w.mana_value) <= i64::from(power)
        },
    )?;
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        look_and_cast,
        "Whenever Velomachus Lorehold attacks, look at the top seven cards of your library. You may cast an instant or sorcery spell with mana value less than or equal to Velomachus Lorehold's power from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::VELOMACHUS_LOREHOLD
};
