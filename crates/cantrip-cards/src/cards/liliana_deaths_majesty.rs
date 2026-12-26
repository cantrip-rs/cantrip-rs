use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// +1: "Create a 2/2 black Zombie creature token. Mill two cards." (CR 111.1, 701.17).
fn zombie_then_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_zombies::<1>(g, item)?;
    g.end_sentence();
    g.mill(item.controller, 2);
    Ok(())
}

/// −3: "Return target creature card from your graveyard to the battlefield. That creature is a black Zombie in addition to its
/// other colors and types." (CR 105.3, 205.1b): both words of the text (CR 612.2), for as long as it stays the object it is.
fn return_as_a_black_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    let words = g.words(item.object);
    let zombie = words.subtype(Subtype::Zombie);
    let black = words.colors(ColorSet::of(Color::Black));
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddColors(black), Duration::Indefinite);
        g.add_effect(item.object, creature, EffectKind::AddSubtype(zombie), Duration::Indefinite);
    });
    Ok(())
}

/// −7: "Destroy all non-Zombie creatures." (CR 701.8, 101.4): a creature that is a Zombie and something else is no non-Zombie one.
fn destroy_all_non_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).has_subtype(zombie)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), zombie_then_mill, "+1: Create a 2/2 black Zombie creature token. Mill two cards."),
        ability(
            loyalty(-3),
            return_as_a_black_zombie,
            "\u{2212}3: Return target creature card from your graveyard to the battlefield. That creature is a black Zombie in addition to its other colors and types.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        ability(loyalty(-7), destroy_all_non_zombies, "\u{2212}7: Destroy all non-Zombie creatures."),
    ],
    ..oracle::LILIANA_DEATHS_MAJESTY
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
