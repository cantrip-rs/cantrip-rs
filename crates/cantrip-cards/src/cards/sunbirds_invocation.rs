use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, choose, library, top_of_library};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from your hand" (CR 601.2a, 603.2, 109.5): a spell cast from its caster's own hand, the trigger
/// about that spell as it sits on the stack. Any spell, creature or not, counts.
fn you_cast_a_spell_from_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && cast_from_your_hand(q, *spell, me.controller) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Reveal the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value X or less
/// from among cards revealed this way without paying its mana cost. Put the rest on the bottom of your library in a random
/// order." X is the mana value of the spell on the stack, its X counted as announced, or as it last was there if it has left
/// (CR 113.7a); with X 0 nothing is revealed. What a card would be cast as is compared, by its own mana value (its X 0). A
/// card that isn't cast goes to the bottom with the rest.
fn reveal_and_cast_one_or_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell);
    let revealed = top_of_library(g, you, x as usize);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &revealed, 1, terms, |_, _, way| way.mana_value <= x)?;
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_your_hand),
        reveal_and_cast_one_or_bottom,
        "Whenever you cast a spell from your hand, reveal the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value X or less from among cards revealed this way without paying its mana cost. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SUNBIRDS_INVOCATION
};
