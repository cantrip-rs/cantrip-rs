use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 8/8 blue Kraken creature token (CR 111.1, 111.4).
pub static KRAKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(8),
    toughness: Some(8),
    ..token!(Kraken)
};

/// "Create an 8/8 blue Kraken creature token."
fn create_a_kraken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KRAKEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever you draw a card" (CR 121.2): once for each card drawn.
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::counters_on_self::<{ CounterKind::Foreshadow as usize }, 1>,
            "Whenever you draw a card, put a foreshadow counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Foreshadow, 8),
            create_a_kraken,
            "Remove eight foreshadow counters from this enchantment: Create an 8/8 blue Kraken creature token.",
        ),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::OMINOUS_SEAS
};

pub static EXTRA: &[&CardDef] = &[&KRAKEN];
