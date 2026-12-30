use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Elemental)
};

/// "Create a 4/4 white Elemental creature token with flying." (CR 701.7a, 111.2)
fn create_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::may_put_a_counter_on_this::<{ CounterKind::Hoofprint as usize }>,
            "Whenever you draw a card, you may put a hoofprint counter on this enchantment.",
        ),
        ability(
            cost("{2}{W}").and(remove_counters(CounterKind::Hoofprint, 4)),
            create_elemental,
            "{2}{W}, Remove four hoofprint counters from this enchantment: Create a 4/4 white Elemental creature token with flying. Activate only during your turn.",
        )
        .condition(cantrip_mechanics::your_turn),
    ],
    ..oracle::HOOFPRINTS_OF_THE_STAG
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
