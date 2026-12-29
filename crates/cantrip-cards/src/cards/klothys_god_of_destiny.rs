use cantrip_api::*;
use cantrip_mechanics::{choose_colors, devotion, effects, targets, triggers::YOUR_FIRST_MAIN_PHASE};
use cantrip_oracle as oracle;

/// "At the beginning of your first main phase, exile target card from a graveyard. If it was a land card, add {R} or {G}.
/// Otherwise, you gain 2 life and Klothys deals 2 damage to each opponent." The card's type is read before it leaves
/// (CR 400.7, 608.2h); a land card that is also another type adds the mana and gains no life (Scryfall ruling). With the
/// target illegal on resolution the ability does not resolve (CR 608.2b).
fn exile_then_add_red_or_green_or_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let land = g.chars(card).is(CardType::Land);
    g.exile(card);
    g.end_sentence();
    if land {
        for color in choose_colors(g, item.controller, item.object, ColorSet::of(Color::Red).with(Color::Green), 1)? {
            g.add_mana(item.controller, color.mana(), 1);
        }
    } else {
        g.gain_life(item.controller, 2);
        effects::damage_each_opponent(g, item, 2);
    }
    Ok(())
}

/// Indestructible is the content's keyword. Klothys is not a creature while your devotion to red and green is less than seven
/// (the same devotion rule as Xenagos, with the two colors of Klothys's cost).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Red as u8) | (1 << Color::Green as u8) }, 7>(
        "As long as your devotion to red and green is less than seven, Klothys isn't a creature.",
    )],
    abilities: &[triggered(
        YOUR_FIRST_MAIN_PHASE,
        exile_then_add_red_or_green_or_drain,
        "At the beginning of your first main phase, exile target card from a graveyard. If it was a land card, add {R} or {G}. Otherwise, you gain 2 life and Klothys deals 2 damage to each opponent.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD])],
    ..oracle::KLOTHYS_GOD_OF_DESTINY
};
