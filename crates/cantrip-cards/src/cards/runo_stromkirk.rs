use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealTopToTransform",
    "reveal the top card of your library?",
    "If it's a creature card with mana value 6 or greater, Runo transforms. The card stays on top either way",
    "Reveal it",
    "Keep it hidden",
);

/// "Look at the top card of your library. You may reveal that card. If a creature card with mana value 6 or greater is revealed
/// this way, transform Runo." (CR 701.20a, 202.3): the card may be revealed whatever it is, and stays on top.
fn look_and_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    if !ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Creature) && g.mana_value(top) >= 6 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Create a tapped and attacking token that's a copy of another target attacking creature. If that creature is a Kraken,
/// Leviathan, Octopus, or Serpent, create two of those tokens instead." (CR 707.2, 508.4): its types are read as the ability
/// resolves, through the words of this text (CR 612.2); each token attacks what its controller chooses as it enters.
fn copy_an_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let chars = g.chars(creature);
    let of_the_deep = [Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent].into_iter().any(|s| chars.has_subtype(words.subtype(s)));
    let values = g.copiable_values(creature);
    g.create_token_copies_attacking(values, item.controller, if of_the_deep { 2 } else { 1 }, true, None)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        copy_an_attacker,
        "Whenever Krothuss attacks, create a tapped and attacking token that's a copy of another target attacking creature. If that creature is a Kraken, Leviathan, Octopus, or Serpent, create two of those tokens instead.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE])],
    ..oracle::KROTHUSS_LORD_OF_THE_DEEP
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::put_first_target_on_top_of_library,
            "When Runo enters, put up to one target creature card from your graveyard on top of your library.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()]),
        triggered(
            triggers::YOUR_UPKEEP,
            look_and_reveal,
            "At the beginning of your upkeep, look at the top card of your library. You may reveal that card. If a creature card with mana value 6 or greater is revealed this way, transform Runo.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::RUNO_STROMKIRK
};
